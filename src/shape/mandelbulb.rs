use lina::{Point3f, vec2, vec3};

use super::Shape;


/// The 3D Mandelbulb as described [here][1].
///
/// [1]: http://www.skytopia.com/project/fractal/mandelbulb.html
pub(crate) struct Mandelbulb {
    pub(crate) power: f32,
    pub(crate) max_iters: u32,
    pub(crate) bailout: f32,
}

impl Mandelbulb {
    pub(crate) fn classic() -> Self {
        Self { power: 8.0, max_iters: 10, bailout: 2.5 }
    }
}

impl Shape for Mandelbulb {
    fn de(&self, p: Point3f) -> f32 {
        let c = p.to_vec();
        let mut z = c;
        let mut dr = 1.0;
        let mut r = z.length();

        for _ in 0..self.max_iters {
            if r > self.bailout {
                break;
            }

            // Convert to spherical coordinates, scale & rotate, convert back.
            let theta = f32::atan2(vec2(z.x, z.y).length(), z.z) * self.power;
            let phi = f32::atan2(z.y, z.x) * self.power;
            dr = self.power * r.powf(self.power - 1.0) * dr + 1.0;
            z = r.powf(self.power) * vec3(
                theta.sin() * phi.cos(),
                theta.sin() * phi.sin(),
                theta.cos(),
            ) + c;
            r = z.length();
        }

        0.5 * r.ln() * r / dr
    }

    fn wgsl(&self) -> &'static str {
        include_str!("mandelbulb.wgsl")
    }

    fn gpu_params(&self) -> [f32; 4] {
        [self.power, self.max_iters as f32, self.bailout, 0.0]
    }
}
