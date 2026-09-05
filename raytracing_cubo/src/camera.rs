use crate::ray::Ray;
use crate::vec3::Vec3;

pub struct Camera {
    pub origin: Vec3,
    pub fov_degrees: f64,
    width: usize,
    height: usize,
    aspect_ratio: f64,
   forward: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Camera {
    pub fn new(
        origin: Vec3,
        look_at: Vec3,
        world_up: Vec3,
        fov_degrees: f64,
        width: usize,
        height: usize,
    ) -> Self {
        let forward = (look_at - origin).normalize();
        let right = forward.cross(&world_up).normalize();
        let up = right.cross(&forward).normalize();

        Camera {
            origin,
            fov_degrees,
            width,
            height,
            aspect_ratio: width as f64 / height as f64,
            forward,
            right,
            up,
        }
    }
    
    pub fn get_ray(&self, px: usize, py: usize) -> Ray {
        let scale = (self.fov_degrees.to_radians() / 2.0).tan();

        let ndc_x = (px as f64 + 0.5) / self.width as f64;
        let ndc_y = (py as f64 + 0.5) / self.height as f64;

        let screen_x = (2.0 * ndc_x - 1.0) * self.aspect_ratio * scale;
        let screen_y = (1.0 - 2.0 * ndc_y) * scale;

        let direction = self.forward + self.right * screen_x + self.up * screen_y;
        Ray::new(self.origin, direction)
    }
}
