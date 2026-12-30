// Optical density of the tint above the blurred image. Shared with Smooth's
// composition renderer. Keep endpoints intact and open up midtone smoke.
pub fn coating(dark: bool, alpha: f32) -> f32 {
    if dark { alpha - 0.65 * alpha * (1.0 - alpha) } else { alpha }
}
