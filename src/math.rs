use std::ops::{Add, Mul, Sub};


/// Linearly interpolates between `a` and `b`.
pub(crate) fn lerp<P, V>(a: P, b: P, t: f32) -> P
where
    P: Copy + Sub<Output = V> + Add<V, Output = P>,
    V: Mul<f32, Output = V>,
{
    a + (b - a) * t
}
