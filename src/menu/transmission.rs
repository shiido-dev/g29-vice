use super::limiter::{self, Limiter, REDLINE, TOP};
// Pedal and engine model for a game that exposes automatic transmission controls.
// Signed road speed in tenths of km/h. Pedal travel, load and torque in per mille.
#[derive(Default)]
pub struct Transmission {
    pub engaged: u32,
    pub warning: u32,
    pub rpm: i32,
    pub stalled: bool,
    pub limiter: Limiter,
    low_ms: u32,
    starter_ms: u32,
}
pub const CLUTCH: u32 = 1;
pub const OPPOSED: u32 = 2;
pub const OVERRUN: u32 = 3;
const LOAD: [i32; 8] = [0, 265, 400, 530, 665, 770, 875, 275];
const LEVERAGE: [i32; 8] = [0, 1000, 800, 655, 520, 430, 360, 1000];
const IDLE: i32 = 850;

pub fn lever(mask: i32) -> u32 {
    if (1..=64).contains(&mask) && mask.count_ones() == 1 {
        mask.trailing_zeros() + 1
    } else {
        0
    }
}

impl Transmission {
    pub fn signal_lost(&mut self) {
        self.engaged = 0;
        self.limiter = Limiter::default();
        self.warning = 0;
        self.starter_ms = 0;
        self.low_ms = 0;
        self.rpm = if self.stalled { 0 } else { IDLE };
    }

    fn select(&mut self, selected: u32, clutch: i32) {
        self.warning = 0;
        if selected == self.engaged {
            return;
        }
        self.engaged = 0;
        if selected == 0 {
            return;
        }
        if clutch < 700 {
            self.warning = CLUTCH;
        } else {
            self.engaged = selected;
            self.limiter = Limiter::default();
        }
    }

    fn engine(&mut self, dt: u32, clutch: i32, coupling: i32, throttle: i32, v: i32) -> i32 {
        if self.stalled {
            // Restart only after deliberately unloading the engine.
            if clutch >= 850 && throttle < 100 {
                self.starter_ms += dt;
            } else {
                self.starter_ms = 0;
            }
            if self.starter_ms >= 400 {
                self.stalled = false;
                self.rpm = IDLE;
                self.starter_ms = 0;
                self.low_ms = 0;
            }
            return 0;
        }
        if self.rpm == 0 {
            self.rpm = IDLE;
        }
        let i = self.engaged as usize;
        let free = IDLE + throttle * 6550 / 1000;
        let wheel_rpm = limiter::road_rpm(i, v);
        let deficit = (1000 - wheel_rpm * 1000 / IDLE).max(0);
        let load = LOAD[i] * deficit / 1000 * coupling / 1000;
        // Low revs provide less torque. A slipping clutch gives the engine time to spin up.
        let available = throttle * (400 + ((self.rpm - IDLE) * 600 / 2600).clamp(0, 600)) / 1000;
        // Allow slip at launch. Once moving, wheel speed and gear define RPM.
        let slip_rpm = (IDLE + 4 * (available - load)).clamp(1, REDLINE);
        let slip = deficit;
        let loaded = wheel_rpm + (slip_rpm - wheel_rpm).max(0) * slip / 1000;
        let target = (free * (1000 - coupling) + loaded * coupling) / 1000;
        self.limiter
            .update(&mut self.rpm, target, wheel_rpm, throttle, coupling, dt);
        if coupling > 600 && self.rpm < 480 && wheel_rpm < 480 {
            self.low_ms += dt;
            if self.low_ms >= 120 {
                self.stalled = true;
                self.limiter = Limiter::default();
                self.rpm = 0;
                return 0;
            }
        } else {
            self.low_ms = 0;
        }
        // Never multiply by a zero launch factor just because the car is stationary.
        // Taller gears pull less at low wheel RPM and regain full demand near peak torque.
        let leverage = LEVERAGE[i] + (1000 - LEVERAGE[i]) * wheel_rpm.min(4000) / 4000;
        let pull = if load == 0 {
            1000
        } else {
            (available * 1000 / load).min(1000)
        };
        leverage * pull / 1000
    }

    pub fn step(&mut self, a: &[i32; 7], speed: i32, dt_ms: u32) -> u32 {
        let speed = speed.clamp(-8000, 8000);
        let clutch = (32767 - a[5].clamp(-32768, 32767)) * 1000 / 65535;
        let gas = a[3].clamp(0, 32767);
        let brake = a[4].clamp(0, 32767);
        self.select(lever(a[6]), clutch);
        let coupling = if self.engaged == 0 {
            0
        } else {
            ((700 - clutch) * 1000 / 620).clamp(0, 1000)
        };
        let v = speed.abs();
        let launch = self.engine(dt_ms.min(100), clutch, coupling, gas * 1000 / 32767, v);
        // The opposite trigger brakes a moving vehicle. Never use it to
        // force an instantaneous reversal or to propel a stationary car.
        let reverse = self.engaged == 7;
        let opposed = if reverse { speed > 7 } else { speed < -7 };
        let mut drag = 0;
        let top = TOP[self.engaged as usize];
        if !self.stalled && top > 0 && coupling > 0 && v > 7 {
            if opposed {
                self.warning = OPPOSED;
                drag = 12500 * coupling / 1000;
            } else if v > top {
                self.warning = OVERRUN;
                let excess = ((v - top) * 1000 / top).min(1000);
                drag = (1800 + excess * 12) * coupling / 1000;
            } else if gas < 500 {
                let rpm = limiter::road_rpm(self.engaged as usize, v);
                drag = (rpm - 1700).max(0) * coupling / 2000;
            }
        }
        if brake > 1000 || drag > 0 {
            let request = brake.max(drag) as u32;
            return if speed > 7 {
                request
            } else if speed < -7 {
                request << 16
            } else {
                0
            };
        }
        if self.stalled || self.engaged == 0 || gas < 500 || self.limiter.cut || v >= top {
            return 0;
        }
        let amount = gas * coupling / 1000 * launch / 1000;
        if reverse {
            amount as u32
        } else {
            (amount as u32) << 16
        }
    }
}
