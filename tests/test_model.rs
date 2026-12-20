#![no_std]
#[path = "../src/menu/keys.rs"]
mod keys;
#[path = "../src/menu/limiter.rs"]
mod limiter;
#[path = "../src/menu/transmission.rs"]
mod transmission;
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {
        core::hint::spin_loop()
    }
}
#[no_mangle]
pub unsafe extern "C" fn step(
    state: *mut transmission::Transmission,
    gas: i32,
    brake: i32,
    clutch: i32,
    mask: i32,
    speed: i32,
    dt: u32,
) -> u64 {
    let b = &mut *state;
    let command = b.step(&[0, 0, 0, gas, brake, clutch, mask], speed, dt);
    command as u64 | ((b.engaged as u64) << 32) | ((b.warning as u64) << 40)
}
#[no_mangle]
pub unsafe extern "C" fn rpm(state: *mut transmission::Transmission) -> i32 {
    let b = &mut *state;
    if b.stalled {
        -1
    } else {
        b.rpm
    }
}
#[no_mangle]
pub unsafe extern "C" fn lost(state: *mut transmission::Transmission) {
    (*state).signal_lost();
}
#[no_mangle]
pub unsafe extern "C" fn page(
    state: *mut keys::PageKeys,
    vk: u32,
    scan: u8,
    held: u32,
    now: u32,
) -> i32 {
    (*state).update(keys::direction(vk, scan), held, now)
}

#[no_mangle]
pub unsafe extern "C" fn flags(state: *mut transmission::Transmission) -> u32 {
    let s = &(*state).limiter;
    (s.active as u32) | ((s.cut as u32) << 1) | ((s.overrun as u32) << 2)
}
#[no_mangle]
pub extern "C" fn state_size() -> usize {
    core::mem::size_of::<transmission::Transmission>()
}
