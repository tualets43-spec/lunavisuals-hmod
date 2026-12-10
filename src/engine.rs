pub const ID: &str = "luna_visuals";

pub const FOV_SCALES: [f32; 6] = [1.0, 0.85, 0.9, 1.1, 1.2, 1.35];

#[derive(Clone, Copy, Default)]
pub struct Settings {
    pub fov_index: usize,
}

pub fn next(current: usize, len: usize) -> usize {
    (current + 1) % len
}

pub fn fov_scale(s: &Settings) -> f32 {
    FOV_SCALES[s.fov_index % FOV_SCALES.len()]
}

pub fn fov_label(s: &Settings) -> String {
    let k = fov_scale(s);
    if (k - 1.0).abs() < f32::EPSILON { "FOV: game's own".into() } else { format!("FOV: x{k:.2}") }
}

pub fn fov_modifier(base: f32, s: &Settings) -> f32 {
    let v = base * fov_scale(s);
    if v.is_finite() && v > 0.0 { v } else { base }
}
