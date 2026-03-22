pub fn clamp(x: f64) -> f64 {
    if(x < 0.0) {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

pub fn to_int(x: f64) -> u32 {
    (x.powf(1.0 / 2.2) * 255.0 + 0.5) as u32
}

