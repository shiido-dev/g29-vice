#![no_std]
// Input backend for VODKA's gamepad interface only. The original SDL runtime
// owns all device handles, hotplug, button mappings and pedal processing.
mod curve;
mod telemetry;
use core::ffi::{c_char, c_void};
type Pad = *mut c_void;
const LEFT_X: i32 = 0;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

mod runtime {
    use super::*;
    #[link(name = "G29SdlRuntime_3_4_22", kind = "raw-dylib")]
    extern "C" {
        pub fn SDL_GetVersion() -> i32;
        pub fn SDL_SetMainReady();
        pub fn SDL_SetHint(key: *const c_char, value: *const c_char) -> bool;
        pub fn SDL_Init(flags: u32) -> bool;
        pub fn SDL_Quit();
        pub fn SDL_GetError() -> *const c_char;
        pub fn SDL_free(memory: *mut c_void);
        pub fn SDL_SetJoystickEventsEnabled(enabled: bool);
        pub fn SDL_SetGamepadEventsEnabled(enabled: bool);
        pub fn SDL_UpdateGamepads();
        pub fn SDL_GetGamepads(count: *mut i32) -> *mut u32;
        pub fn SDL_OpenGamepad(id: u32) -> Pad;
        pub fn SDL_CloseGamepad(pad: Pad);
        pub fn SDL_GamepadConnected(pad: Pad) -> bool;
        pub fn SDL_GetGamepadName(pad: Pad) -> *const c_char;
        pub fn SDL_GetGamepadVendor(pad: Pad) -> u16;
        pub fn SDL_GetGamepadProduct(pad: Pad) -> u16;
        pub fn SDL_GetGamepadJoystick(pad: Pad) -> *mut c_void;
        pub fn SDL_GetJoystickAxis(joystick: *mut c_void, axis: i32) -> i16;
        pub fn SDL_GetJoystickButton(joystick: *mut c_void, button: i32) -> bool;
        pub fn SDL_GetGamepadButton(pad: Pad, button: i32) -> bool;
        pub fn SDL_GetGamepadAxis(pad: Pad, axis: i32) -> i16;
        pub fn SDL_RumbleGamepad(pad: Pad, low: u16, high: u16, duration: u32) -> bool;
    }
}

unsafe fn is_g29(pad: Pad) -> bool {
    !pad.is_null()
        && runtime::SDL_GetGamepadVendor(pad) == 0x046d
        && runtime::SDL_GetGamepadProduct(pad) == 0xc24f
}

#[no_mangle]
pub extern "C" fn G29_AdjustSteering(raw: i16) -> i16 {
    unsafe { telemetry::current(raw) }
}

#[no_mangle]
pub unsafe extern "C" fn G29_SDL_GetGamepadAxis(pad: Pad, axis: i32) -> i16 {
    let raw = runtime::SDL_GetGamepadAxis(pad, axis);
    match axis {
        LEFT_X if is_g29(pad) => telemetry::sample(pad, raw),
        4 | 5 if is_g29(pad) => telemetry::trigger(axis, raw),
        _ => raw,
    }
}

#[no_mangle]
pub unsafe extern "C" fn G29_SDL_GetGamepadName(pad: Pad) -> *const c_char {
    if is_g29(pad) {
        c"G29 Driving F3".as_ptr()
    } else {
        runtime::SDL_GetGamepadName(pad)
    }
}

#[no_mangle]
pub unsafe extern "C" fn G29_SDL_RumbleGamepad(
    pad: Pad,
    low: u16,
    high: u16,
    duration: u32,
) -> bool {
    // G29 is input-only. Never translate gamepad vibration into wheel forces.
    if is_g29(pad) {
        return true;
    }
    runtime::SDL_RumbleGamepad(pad, low, high, duration)
}

#[no_mangle]
pub unsafe extern "C" fn G29_SDL_GetVersion() -> i32 {
    runtime::SDL_GetVersion()
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_SetMainReady() {
    runtime::SDL_SetMainReady()
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_SetHint(key: *const c_char, value: *const c_char) -> bool {
    runtime::SDL_SetHint(key, value)
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_Init(flags: u32) -> bool {
    let ready = runtime::SDL_Init(flags);
    if ready {
        telemetry::start();
    }
    ready
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_Quit() {
    telemetry::stop();
    runtime::SDL_Quit()
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_GetError() -> *const c_char {
    runtime::SDL_GetError()
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_free(memory: *mut c_void) {
    runtime::SDL_free(memory)
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_SetJoystickEventsEnabled(enabled: bool) {
    runtime::SDL_SetJoystickEventsEnabled(enabled)
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_SetGamepadEventsEnabled(enabled: bool) {
    runtime::SDL_SetGamepadEventsEnabled(enabled)
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_UpdateGamepads() {
    runtime::SDL_UpdateGamepads()
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_GetGamepads(count: *mut i32) -> *mut u32 {
    runtime::SDL_GetGamepads(count)
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_OpenGamepad(id: u32) -> Pad {
    runtime::SDL_OpenGamepad(id)
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_CloseGamepad(pad: Pad) {
    runtime::SDL_CloseGamepad(pad)
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_GamepadConnected(pad: Pad) -> bool {
    runtime::SDL_GamepadConnected(pad)
}
#[no_mangle]
pub unsafe extern "C" fn G29_SDL_GetGamepadButton(pad: Pad, button: i32) -> bool {
    runtime::SDL_GetGamepadButton(pad, button)
}
