// One fixed ratio per H position. Speed is in tenths of km/h.
// Wheel-driven overrun can exceed the fuel cut; cutting fuel cannot stop the wheels.
pub const REDLINE: i32 = 6800;
const RETURN: i32 = 6300;
const CUT_MS: u32 = 90;
const CHASE_MS: u32 = 90;
pub const TOP: [i32; 8] = [0, 450, 820, 1250, 1730, 2250, 2900, 320];

#[derive(Default)]
pub struct Limiter {
    pub active: bool,
    pub cut: bool,
    pub overrun: bool,
    cycle: u32,
}

pub fn road_rpm(gear: usize, speed: i32) -> i32 {
    if gear == 0 {
        0
    } else {
        (speed * REDLINE / TOP[gear]).min(8500)
    }
}

impl Limiter {
    pub fn update(
        &mut self,
        rpm: &mut i32,
        target: i32,
        wheel_rpm: i32,
        throttle: i32,
        coupling: i32,
        dt: u32,
    ) {
        let locked = coupling > 900;
        self.overrun = locked && wheel_rpm > REDLINE + 80;
        let want_cut = throttle >= 80 && target >= REDLINE;
        let in_band = self.active && throttle >= 80 && target >= REDLINE - 100;
        let needs_cycle = want_cut || in_band;
        let goal = if self.overrun {
            wheel_rpm
        } else {
            target.min(REDLINE)
        };
        let rate = if self.overrun {
            30
        } else if locked && wheel_rpm > 1500 {
            20
        } else if goal > *rpm {
            8
        } else {
            6
        };
        let step = dt as i32 * rate;
        *rpm += (goal - *rpm).clamp(-step, step);

        if !needs_cycle || self.overrun {
            self.active = false;
            self.cycle = 0;
        } else if !self.active && (*rpm >= REDLINE || (locked && wheel_rpm >= REDLINE)) {
            self.active = true;
            self.cycle = 0;
        } else if self.active {
            self.cycle += dt;
            if self.cycle >= CUT_MS + CHASE_MS {
                self.cycle -= CUT_MS + CHASE_MS;
            }
        }
        self.cut = self.overrun || (self.active && self.cycle < CUT_MS);
        if self.active {
            // Small ripple with a coupled driveline; larger while free-revving.
            let drop = if locked { 130 } else { REDLINE - RETURN };
            let phase = if self.cycle < CUT_MS {
                self.cycle * 1000 / CUT_MS
            } else {
                (CUT_MS + CHASE_MS - self.cycle) * 1000 / CHASE_MS
            };
            *rpm = REDLINE - drop * phase as i32 / 1000;
        }
    }
}
