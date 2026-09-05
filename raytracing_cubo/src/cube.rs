use crate::hittable::{HitRecord, Hittable};
use crate::ray::Ray;
use crate::vec3::Vec3;

pub struct Cube {
    pub min: Vec3, 
    pub max: Vec3, 
    pub color: Vec3,
}

impl Cube {
    pub fn new(center: Vec3, size: f64, color: Vec3) -> Self {
        let half = size / 2.0;
        Cube {
            min: Vec3::new(center.x - half, center.y - half, center.z - half),
            max: Vec3::new(center.x + half, center.y + half, center.z + half),
            color,
        }
    }

    fn normal_at(&self, point: &Vec3) -> Vec3 {
        let eps = 1e-4;
        if (point.x - self.min.x).abs() < eps {
            Vec3::new(-1.0, 0.0, 0.0)
        } else if (point.x - self.max.x).abs() < eps {
            Vec3::new(1.0, 0.0, 0.0)
        } else if (point.y - self.min.y).abs() < eps {
            Vec3::new(0.0, -1.0, 0.0)
        } else if (point.y - self.max.y).abs() < eps {
            Vec3::new(0.0, 1.0, 0.0)
        } else if (point.z - self.min.z).abs() < eps {
            Vec3::new(0.0, 0.0, -1.0)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        }
    }
}

impl Hittable for Cube {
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
        let normal = self.normal_at(&point);

        Some(HitRecord {
            t,
            point,
            normal,
            color: self.color,
        })
    }
}

pub fn slab_intersect(ray: &Ray, min: &Vec3, max: &Vec3) -> Option<(f64, f64)> {
    let mut t_min = f64::NEG_INFINITY;
    let mut t_max = f64::INFINITY;

    let axes = [
        (ray.origin.x, ray.direction.x, min.x, max.x),
        (ray.origin.y, ray.direction.y, min.y, max.y),
        (ray.origin.z, ray.direction.z, min.z, max.z),
    ];

    for (origin, dir, lo, hi) in axes {
        if dir.abs() < 1e-8 {
            if origin < lo || origin > hi {
                return None;
            }
        } else {
            let inv_d = 1.0 / dir;
            let mut t0 = (lo - origin) * inv_d;
            let mut t1 = (hi - origin) * inv_d;
            if t0 > t1 {
                std::mem::swap(&mut t0, &mut t1);
            }
            t_min = t_min.max(t0);
            t_max = t_max.min(t1);
            if t_min > t_max {
                return None;
            }
        }
    }

    Some((t_min, t_max))
}

