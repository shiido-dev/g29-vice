/// SDL reports the negative endpoint with one more count than the positive.
pub fn adjust(raw: i16, compensation: u32, center: u32) -> i16 {
    let value = i64::from(raw);
    let limit = if value < 0 { 32768 } else { 32767 };
    let center = i64::from(center.min(100)); // per mille
    let floor = i64::from(compensation.min(45)) * 10; // percent to per mille
    let active = value.abs() * 1000 - limit * center;
    if active <= 0 {
        return 0;
    }
    let span = 1000 - center;
    let numerator = limit * floor * span + active * (1000 - floor);
    let magnitude = (numerator + 500 * span) / (1000 * span);
    (value.signum() * magnitude) as i16
}
