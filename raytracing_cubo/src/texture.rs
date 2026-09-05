use crate::vec3::Vec3;

pub struct CheckerTexture {
    pub color_a: Vec3,
    pub color_b: Vec3,
    pub scale: f64, 
}

impl CheckerTexture {
    pub fn new(color_a: Vec3, color_b: Vec3, scale: f64) -> Self {
        CheckerTexture {
            color_a,
            color_b,
            scale,
        }
    }

    pub fn sample(&self, u: f64, v: f64) -> Vec3 {
        let cell_u = (u * self.scale).floor() as i64;
        let cell_v = (v * self.scale).floor() as i64;
        if (cell_u + cell_v) % 2 == 0 {
            self.color_a
        } else {
            self.color_b
        }
    }
}
