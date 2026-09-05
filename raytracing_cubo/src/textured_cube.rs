use crate::cube::slab_intersect;
use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::texture::CheckerTexture;
use crate::vec3::Vec3;

pub struct TexturedCube {
    pub min: Vec3,
    pub max: Vec3,
    pub texture: CheckerTexture,
}

impl TexturedCube {
    pub fn new(center: Vec3, size: f64, texture: CheckerTexture) -> Self {
        let half = size / 2.0;
        TexturedCube {
            min: Vec3::new(center.x - half, center.y - half, center.z - half),
            max: Vec3::new(center.x + half, center.y + half, center.z + half),
            texture,
        }
    }

    fn face_normal_and_uv(&self, point: &Vec3) -> (Vec3, f64, f64) {
        let eps = 1e-4;
        let size_x = self.max.x - self.min.x;
        let size_y = self.max.y - self.min.y;
        let size_z = self.max.z - self.min.z;

        if (point.x - self.min.x).abs() < eps {
            let u = (point.z - self.min.z) / size_z;
            let v = (point.y - self.min.y) / size_y;
            (Vec3::new(-1.0, 0.0, 0.0), u, v)
        } else if (point.x - self.max.x).abs() < eps {
            let u = 1.0 - (point.z - self.min.z) / size_z;
            let v = (point.y - self.min.y) / size_y;
            (Vec3::new(1.0, 0.0, 0.0), u, v)
        } else if (point.y - self.min.y).abs() < eps {
            let u = (point.x - self.min.x) / size_x;
            let v = (point.z - self.min.z) / size_z;
            (Vec3::new(0.0, -1.0, 0.0), u, v)
        } else if (point.y - self.max.y).abs() < eps {
            let u = (point.x - self.min.x) / size_x;
            let v = 1.0 - (point.z - self.min.z) / size_z;
            (Vec3::new(0.0, 1.0, 0.0), u, v)
        } else if (point.z - self.min.z).abs() < eps {
            let u = 1.0 - (point.x - self.min.x) / size_x;
            let v = (point.y - self.min.y) / size_y;
            (Vec3::new(0.0, 0.0, -1.0), u, v)
        } else {
            let u = (point.x - self.min.x) / size_x;
            let v = (point.y - self.min.y) / size_y;
            (Vec3::new(0.0, 0.0, 1.0), u, v)
        }
    }
}

impl Hittable for TexturedCube {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<HitRecord> {
        let (t_enter, t_exit) = slab_intersect(ray, &self.min, &self.max)?;

        let t = if t_enter > t_min && t_enter < t_max {
            t_enter
        } else if t_exit > t_min && t_exit < t_max {
            t_exit
        } else {
            return None;
        };

        let point = ray.at(t);
        let (normal, u, v) = self.face_normal_and_uv(&point);
        let color = self.texture.sample(u, v);

        Some(HitRecord {
            t,
            point,
            normal,
            color,
        })
    }
}