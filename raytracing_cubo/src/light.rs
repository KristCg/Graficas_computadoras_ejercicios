use crate::vec3::Vec3;

pub struct PointLight {
    pub position: Vec3,
    pub intensity: f64, 
    pub color: Vec3,
}

impl PointLight {
    pub fn new(position: Vec3, intensity: f64, color: Vec3) -> Self {
        PointLight {
            position,
            intensity,
            color,
        }
    }
}