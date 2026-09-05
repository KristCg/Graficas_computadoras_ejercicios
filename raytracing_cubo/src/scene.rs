use crate::hittable::Hittable;
use crate::light::PointLight;
use crate::ray::Ray;
use crate::vec3::Vec3;

pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<PointLight>,
    pub background: Vec3,
    pub ambient: f64,
}

impl Scene {
    pub fn new(background: Vec3, ambient: f64) -> Self {
        Scene {
            objects: Vec::new(),
            lights: Vec::new(),
            background,
            ambient,
        }
    }

    pub fn add_object(&mut self, object: Box<dyn Hittable>) {
        self.objects.push(object);
    }

    pub fn add_light(&mut self, light: PointLight) {
        self.lights.push(light);
    }

    fn closest_hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<crate::hittable::HitRecord> {
        let mut closest_t = t_max;
        let mut result = None;

        for object in &self.objects {
            if let Some(hit) = object.hit(ray, t_min, closest_t) {
                closest_t = hit.t;
                result = Some(hit);
            }
        }

        result
    }

    pub fn trace(&self, ray: &Ray) -> Vec3 {
        let hit = match self.closest_hit(ray, 0.001, f64::INFINITY) {
            Some(h) => h,
            None => return self.background,
        };

        let mut color = hit.color * self.ambient;
        let view_dir = -ray.direction;

        for light in &self.lights {
            let to_light = light.position - hit.point;
            let distance_to_light = to_light.length();
            let light_dir = to_light.normalize();

            let shadow_ray = Ray::new(hit.point, light_dir);
            let in_shadow = self
                .closest_hit(&shadow_ray, 0.001, distance_to_light)
                .is_some();

            if in_shadow {
                continue;
            }

            let diff_strength = hit.normal.dot(&light_dir).max(0.0);
            let diffuse = hit.color.mul_componentwise(&light.color) * diff_strength * light.intensity;

            let reflect_dir = (-light_dir).reflect(&hit.normal);
            let spec_strength = reflect_dir.dot(&view_dir).max(0.0).powf(32.0);
            let specular = light.color * spec_strength * light.intensity * 0.5;

            color = color + diffuse + specular;
        }

        color.clamp01()
    }
}
