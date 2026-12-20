// Debounce both ViceHook transitions and the foreground key-state fallback.
// PgDn also arrives as NumPad3 on some layouts. The top-row minus is an alternate.
pub const UP: u32 = 2;
pub const DOWN: u32 = 4;
pub fn direction(vk: u32, scan: u8) -> u32 {
    match vk {
        0x22 | 0x63 | 0xbd => DOWN,
        0x21 | 0x69 | 0xbb => UP,
        _ if scan == 0x51 => DOWN,
        _ if scan == 0x49 => UP,
        _ => 0,
    }
}

#[derive(Default)]
pub struct PageKeys {
    previous: u32,
    last: u32,
    at: u32,
}
impl PageKeys {
    pub fn update(&mut self, event: u32, held: u32, now: u32) -> i32 {
        let edge = (held & !self.previous) | (event & (UP | DOWN));
        self.previous = held;
        if edge == 0 || (edge == self.last && now.wrapping_sub(self.at) < 85) {
            return 0;
        }
        self.last = edge;
        self.at = now;
        match edge {
            UP => 1,
            DOWN => -1,
            _ => 0,
        }
    }
}
