use crate::{ray::Ray, vec3::Vec3, color::Color, hit::{Hittable, HitRecord}};

pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub color: Color,
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let oc = ray.origin - self.center;
        let a = ray.dir.dot(ray.dir);
        let half_b = oc.dot(ray.dir);
        let c = oc.dot(oc) - self.radius * self.radius;
        let disc = half_b*half_b - a*c;
        if disc < 0.0 { return None; }
        let sq = disc.sqrt();

        let mut t = (-half_b - sq) / a;
        if t < t_min || t > t_max {
            t = (-half_b + sq) / a;
            if t < t_min || t > t_max { return None; }
        }
        let p = ray.at(t);
        let n = (p - self.center) / self.radius;
        Some(HitRecord { t, p, n: n.normalize(), color: self.color })
    }
}
