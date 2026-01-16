use crate::{ray::Ray, vec3::Vec3, color::Color, hit::{Hittable, HitRecord}};

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub color: Color,
}

impl Hittable for Plane {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let denom = self.normal.dot(ray.dir);
        if denom.abs() < 1e-6 { return None; }
        let t = (self.point - ray.origin).dot(self.normal) / denom;
        if t < t_min || t > t_max { return None; }
        let p = ray.at(t);
        let mut n = self.normal;
        if n.dot(ray.dir) > 0.0 { n = -n; }
        Some(HitRecord { t, p, n: n.normalize(), color: self.color })
    }
}
