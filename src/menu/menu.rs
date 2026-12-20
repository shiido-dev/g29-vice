#![no_std]
// G29 menu for the ViceHook 0.3.5 script and overlay API.
// API reference: https://kerosene.gg/research/modding/vicehook/
use core::{
    ffi::{c_char, c_void},
    sync::atomic::{AtomicPtr, AtomicU32, Ordering::*},
};
mod display;
mod keys;
mod limiter;
mod transmission;
mod vehicle;
type Ptr = *mut c_void;
type Text = *const c_char;
type Handler = unsafe extern "C" fn(u32, u16, u8, i32, i32, i32, i32);
type Frame = [AtomicU32; 12];

#[link(name = "ViceHook", kind = "raw-dylib")]
extern "C" {
    fn scriptRegister(module: Ptr, main: unsafe extern "C" fn());
    fn scriptUnregister(module: Ptr);
    fn scriptWait(ms: u32);
    fn keyboardHandlerRegister(handler: Handler);
    fn keyboardHandlerUnregister(handler: Handler);
    fn logLine(text: Text);
    fn drawRect(x: f32, y: f32, w: f32, h: f32, rgba: u32);
    fn drawText(text: Text, x: f32, y: f32, size: f32, rgba: u32, align: i32);
}
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn GetTickCount() -> u32;
    fn OpenFileMappingA(access: u32, inherit: i32, name: *const u8) -> Ptr;
    fn MapViewOfFile(handle: Ptr, access: u32, high: u32, low: u32, size: usize) -> Ptr;
    fn CloseHandle(handle: Ptr) -> i32;
    fn UnmapViewOfFile(view: Ptr) -> i32;
    fn GetModuleHandleA(name: Text) -> Ptr;
    fn GetModuleFileNameW(module: Ptr, name: *mut u16, size: u32) -> u32;
    fn GetPrivateProfileIntW(
        section: *const u16,
        key: *const u16,
        default: i32,
        path: *const u16,
    ) -> u32;
    fn WritePrivateProfileStringW(
        section: *const u16,
        key: *const u16,
        value: *const u16,
        path: *const u16,
    ) -> i32;
}

#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetAsyncKeyState(key: i32) -> i16;
    fn GetForegroundWindow() -> Ptr;
    fn GetWindowThreadProcessId(window: Ptr, pid: *mut u32) -> u32;
}

unsafe fn page_state() -> u32 {
    let mut pid = 0;
    GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
    if pid != GetCurrentProcessId() || GetAsyncKeyState(0x12) < 0 {
        return 0;
    }
    let mut down = 0;
    if GetAsyncKeyState(0x22) < 0 {
        down |= keys::DOWN;
    }
    if GetAsyncKeyState(0x21) < 0 {
        down |= keys::UP;
    }
    down
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        unsafe { scriptWait(1000) }
    }
}
#[no_mangle]
pub static _fltused: i32 = 0;

static VIEW: AtomicPtr<Frame> = AtomicPtr::new(core::ptr::null_mut());
static KEYS: AtomicU32 = AtomicU32::new(0);
const SECTION: [u16; 4] = [71, 50, 57, 0]; // G29
const SETTING: [u16; 6] = [67, 117, 114, 118, 101, 0]; // Curve
const DEFAULT: u32 = 22 | (15 << 8);

unsafe fn connect() -> *mut Frame {
    let mut name = *b"Local\\G29Panel_00000000\0";
    let pid = GetCurrentProcessId();
    for i in 0..8 {
        name[15 + i] = b"0123456789ABCDEF"[((pid >> (28 - 4 * i)) & 15) as usize];
    }
    let h = OpenFileMappingA(6, 0, name.as_ptr());
    if h.is_null() {
        return core::ptr::null_mut();
    }
    let view = MapViewOfFile(h, 6, 0, 0, 48) as *mut Frame;
    CloseHandle(h);
    if !view.is_null() && (*view)[0].load(Acquire) != 0x47323902 {
        UnmapViewOfFile(view.cast());
        return core::ptr::null_mut();
    }
    view
}

unsafe fn path(buf: &mut [u16; 512], filename: &[u8]) -> bool {
    let module = GetModuleHandleA(c"ViceHook.dll".as_ptr());
    if module.is_null() {
        return false;
    }
    let mut n = GetModuleFileNameW(module, buf.as_mut_ptr(), 512) as usize;
    if n >= 512 {
        return false;
    }
    while n > 0 && buf[n - 1] != 92 {
        n -= 1;
    }
    if n == 0 || n + filename.len() > buf.len() {
        return false;
    }
    for (i, b) in filename.iter().enumerate() {
        buf[n + i] = *b as u16;
    }
    true
}

unsafe fn save(path: *const u16, value: u32) -> bool {
    let mut digits = [0u16; 6];
    let mut pos = 5;
    let mut v = value;
    while pos > 0 {
        pos -= 1;
        digits[pos] = 48 + (v % 10) as u16;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    WritePrivateProfileStringW(
        SECTION.as_ptr(),
        SETTING.as_ptr(),
        digits.as_ptr().add(pos),
        path,
    ) != 0
}

unsafe extern "C" fn key(
    vk: u32,
    _count: u16,
    scan: u8,
    _extended: i32,
    alt: i32,
    was_down: i32,
    up: i32,
) {
    if was_down != 0 || up != 0 || alt != 0 {
        return;
    }
    let mask = match vk {
        0x72 => 1,
        0x4D => 32,
        0x6b => 8,
        0x6d => 16,
        _ => keys::direction(vk, scan),
    };
    if mask != 0 {
        KEYS.fetch_or(mask, Relaxed);
    }
}

unsafe extern "C" fn run() {
    let mut view = connect();
    for _ in 0..20 {
        if !view.is_null() {
            break;
        }
        scriptWait(500);
        view = connect();
    }
    if view.is_null() {
        logLine(c"[G29] F3 profile not active, menu idle".as_ptr());
        loop {
            scriptWait(30000)
        }
    }
    VIEW.store(view, Release);
    let data = &*view;
    // One script fiber owns the settings path for the lifetime of this plugin.
    static mut PATH_BUFFER: [u16; 512] = [0; 512];
    let file = &mut *(&raw mut PATH_BUFFER);
    let has_path = path(file, b"G29Menu.ini\0");
    let mut cfg = if has_path {
        GetPrivateProfileIntW(
            SECTION.as_ptr(),
            SETTING.as_ptr(),
            DEFAULT as i32,
            file.as_ptr(),
        )
    } else {
        DEFAULT
    };
    if cfg > 0xffff || cfg & 255 > 45 || cfg >> 8 > 100 {
        cfg = DEFAULT;
    }
    let mut comp = (cfg & 255) as i32;
    let mut center = (cfg >> 8) as i32;
    let mut pages = keys::PageKeys::default();
    let mut last_tick = GetTickCount();
    let mut visible = false;
    let supported = vehicle::supported();
    if !supported {
        logLine(c"[G29] Missing vehicle API, manual unavailable".as_ptr());
    }
    let mut car = None;
    let mut gearbox = transmission::Transmission::default();
    let mut notice = 0;
    let mut notice_at = 0u32;
    let mut saved = has_path;
    let mut values = [0i32; 7];
    let mut clutch_seen = false;
    let mut sampled = false;
    data[1].store(cfg, Release);
    KEYS.store(0, Relaxed);
    logLine(c"[G29] F3 ready on ViceHook overlay, limiter 6800".as_ptr());
    loop {
        let keys = KEYS.swap(0, AcqRel);
        if keys & 1 != 0 {
            visible = !visible;
            logLine(if visible {
                c"[G29] menu opened".as_ptr()
            } else {
                c"[G29] menu closed".as_ptr()
            });
        }
        let now = GetTickCount();
        let dt = now.wrapping_sub(last_tick);
        last_tick = now;
        let delta = if visible {
            pages.update(keys, page_state(), now)
        } else {
            pages = keys::PageKeys::default();
            0
        };
        if visible && (delta != 0 || keys & 24 != 0) {
            comp = (comp + delta).clamp(0, 45);
            center = (center + ((keys >> 3) & 1) as i32 - ((keys >> 4) & 1) as i32).clamp(0, 100);
            cfg = comp as u32 | ((center as u32) << 8);
            saved = has_path && save(file.as_ptr(), cfg);
        }
        if visible || car.is_some() {
            let seq = data[2].load(Acquire);
            if seq != 0 && seq & 1 == 0 {
                let mut tmp = [0i32; 7];
                for i in 0..7 {
                    tmp[i] = data[3 + i].load(Relaxed) as i32;
                }
                core::sync::atomic::fence(Acquire);
                if seq == data[2].load(Relaxed) {
                    values = tmp;
                    sampled = true;
                }
            }
            let age = GetTickCount().wrapping_sub(values[0] as u32);
            let online = sampled && age < 250;
            clutch_seen = online && (clutch_seen || values[5] != 0);
            let toggle = visible && keys & 32 != 0;
            let driver = if supported && (car.is_some() || toggle) {
                vehicle::driver()
            } else {
                None
            };
            if toggle {
                notice_at = now;
                notice = if !supported {
                    4
                } else if !online {
                    5
                } else if values[3] > 1200 {
                    6
                } else if let Some(active) = car {
                    if gearbox.stalled && driver.map(|pair| pair.0) == Some(active) {
                        vehicle::ignition(active, true);
                    }
                    car = None;
                    logLine(c"[G29] automatic".as_ptr());
                    0
                } else if let Some((id, _)) = driver {
                    car = Some(id);
                    gearbox = transmission::Transmission::default();
                    logLine(c"[G29] manual enabled for driver".as_ptr());
                    0
                } else {
                    7
                };
            }
            if let Some(id) = car {
                if let Some((vehicle, speed)) = driver {
                    if id != vehicle {
                        car = None;
                    } else {
                        let pair = if online {
                            let stalled = gearbox.stalled;
                            let command = gearbox.step(&values, speed, dt);
                            if stalled != gearbox.stalled {
                                vehicle::ignition(vehicle, !gearbox.stalled);
                                logLine(if gearbox.stalled {
                                    c"[G29] engine stalled".as_ptr()
                                } else {
                                    c"[G29] engine restarted".as_ptr()
                                });
                            }
                            command
                        } else {
                            gearbox.signal_lost();
                            0
                        };
                        data[10].store(pair, Release);
                        data[11].store(now, Release);
                    }
                } else {
                    car = None;
                }
                if car.is_none() {
                    logLine(c"[G29] driver changed, automatic".as_ptr());
                }
            }
            if visible {
                let warning = if now.wrapping_sub(notice_at) < 2500 && notice != 0 {
                    notice
                } else if car.is_some() {
                    gearbox.warning
                } else {
                    0
                };
                display::panel(&values, online, clutch_seen, comp, center, saved);
                display::mode(car.is_some(), gearbox.engaged, warning);
                if car.is_some() {
                    display::engine(
                        gearbox.rpm,
                        gearbox.stalled,
                        online,
                        gearbox.limiter.active,
                        gearbox.limiter.overrun,
                    );
                }
            } else if car.is_some() && gearbox.stalled {
                display::stall_alert();
            } else if car.is_some() && online && (gearbox.limiter.active || gearbox.limiter.overrun)
            {
                display::limit_alert(gearbox.limiter.overrun);
            }
        }
        let mode = if car.is_some() { 3 } else { visible as u32 };
        let setting = cfg | (mode << 16);
        if data[1].load(Relaxed) != setting {
            data[1].store(setting, Release);
        }
        scriptWait(0);
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(module: Ptr, reason: u32, _reserved: Ptr) -> i32 {
    if reason == 1 {
        scriptRegister(module, run);
        keyboardHandlerRegister(key);
    } else if reason == 0 {
        keyboardHandlerUnregister(key);
        scriptUnregister(module);
        let p = VIEW.swap(core::ptr::null_mut(), AcqRel);
        if !p.is_null() {
            (*p)[1].fetch_and(0xffff, AcqRel);
            UnmapViewOfFile(p.cast());
        }
    }
    1
}
