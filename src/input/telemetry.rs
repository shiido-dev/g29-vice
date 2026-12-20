// Local, per-process telemetry. All fields are aligned 32-bit words.
// 0 magic, 1 packed settings, 2 sequence, 3 timestamp, 4..9 readings.
// The ASI writes settings (1), manual triggers (10) and command timestamp (11). No disk access on the controller thread.
use super::{runtime, Pad};
use core::ffi::c_void;
use core::sync::atomic::{AtomicPtr, AtomicU32, Ordering::*};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn GetTickCount() -> u32;
    fn CreateFileMappingA(
        file: *mut c_void,
        security: *mut c_void,
        protection: u32,
        high: u32,
        size: u32,
        name: *const u8,
    ) -> *mut c_void;
    fn MapViewOfFile(
        handle: *mut c_void,
        access: u32,
        high: u32,
        low: u32,
        size: usize,
    ) -> *mut c_void;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn UnmapViewOfFile(view: *mut c_void) -> i32;
    fn AcquireSRWLockExclusive(lock: *mut usize);
    fn ReleaseSRWLockExclusive(lock: *mut usize);
}
const DEFAULT: u32 = 22 | (15 << 8);
type Words = [AtomicU32; 12];
static VIEW: AtomicPtr<Words> = AtomicPtr::new(core::ptr::null_mut());
static mut HANDLE: *mut c_void = core::ptr::null_mut();
static mut LOCK: usize = 0;

pub unsafe fn start() {
    let lock = &raw mut LOCK;
    AcquireSRWLockExclusive(lock);
    if VIEW.load(Relaxed).is_null() {
        let mut name = *b"Local\\G29Panel_00000000\0";
        let pid = GetCurrentProcessId();
        for i in 0..8 {
            name[15 + i] = b"0123456789ABCDEF"[((pid >> (28 - 4 * i)) & 15) as usize];
        }
        let h = CreateFileMappingA(-1isize as _, core::ptr::null_mut(), 4, 0, 48, name.as_ptr());
        if !h.is_null() {
            let view = MapViewOfFile(h, 6, 0, 0, 48) as *mut Words;
            if let Some(w) = view.as_ref() {
                HANDLE = h;
                w[1].store(DEFAULT, Relaxed);
                w[0].store(0x47323902, Release);
                VIEW.store(view, Release);
            } else {
                CloseHandle(h);
            }
        }
    }
    ReleaseSRWLockExclusive(lock);
}

pub unsafe fn stop() {
    let lock = &raw mut LOCK;
    AcquireSRWLockExclusive(lock);
    let view = VIEW.swap(core::ptr::null_mut(), AcqRel);
    if !view.is_null() {
        (*view)[0].store(0, Release);
        UnmapViewOfFile(view.cast());
        CloseHandle(HANDLE);
        HANDLE = core::ptr::null_mut();
    }
    ReleaseSRWLockExclusive(lock);
}

pub fn adjust(raw: i16, packed: u32) -> i16 {
    super::curve::adjust(raw, packed & 255, (packed >> 8) & 255)
}

unsafe fn settings() -> u32 {
    let lock = &raw mut LOCK;
    AcquireSRWLockExclusive(lock);
    let config = VIEW
        .load(Acquire)
        .as_ref()
        .map_or(DEFAULT, |w| w[1].load(Acquire));
    ReleaseSRWLockExclusive(lock);
    config
}

pub unsafe fn current(raw: i16) -> i16 {
    adjust(raw, settings())
}

pub unsafe fn sample(pad: Pad, raw: i16) -> i16 {
    // Bit 16 requests dashboard telemetry. Steering always remains active.
    let config = settings();
    if config & (1 << 16) == 0 {
        return adjust(raw, config);
    }
    // Gather SDL values before taking the lock, so closing SDL cannot deadlock.
    let joy = runtime::SDL_GetGamepadJoystick(pad);
    if joy.is_null() {
        return current(raw);
    }
    let gas = runtime::SDL_GetGamepadAxis(pad, 5);
    let brake = runtime::SDL_GetGamepadAxis(pad, 4);
    let clutch = runtime::SDL_GetJoystickAxis(joy, 3);
    let mut gears: u32 = 0;
    for bit in 0..7 {
        if runtime::SDL_GetJoystickButton(joy, 12 + bit) {
            gears |= 1 << bit;
        }
    }
    let lock = &raw mut LOCK;
    AcquireSRWLockExclusive(lock);
    let mut out = adjust(raw, DEFAULT);
    if let Some(w) = VIEW.load(Acquire).as_ref() {
        out = adjust(raw, w[1].load(Acquire));
        w[2].fetch_add(1, AcqRel);
        w[3].store(GetTickCount(), Relaxed);
        w[4].store(raw as u32, Relaxed);
        w[5].store(out as u32, Relaxed);
        w[6].store(gas as u32, Relaxed);
        w[7].store(brake as u32, Relaxed);
        w[8].store(clutch as u32, Relaxed);
        w[9].store(gears, Relaxed);
        w[2].fetch_add(1, Release);
    }
    ReleaseSRWLockExclusive(lock);
    out
}

// In manual mode the plugin publishes both triggers as one coherent command.
// Never replay old throttle when the script stops ticking.
pub unsafe fn trigger(axis: i32, original: i16) -> i16 {
    let lock = &raw mut LOCK;
    AcquireSRWLockExclusive(lock);
    let mut result = original;
    if let Some(w) = VIEW.load(Acquire).as_ref() {
        if w[1].load(Acquire) & (1 << 17) != 0 {
            let stamp = w[11].load(Acquire);
            let pair = w[10].load(Acquire);
            result = if GetTickCount().wrapping_sub(stamp) > 250 {
                0
            } else if axis == 4 {
                (pair & 32767) as i16
            } else {
                ((pair >> 16) & 32767) as i16
            };
        }
    }
    ReleaseSRWLockExclusive(lock);
    result
}
