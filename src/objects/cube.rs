use crate::{ray::Ray, vec3::Vec3, color::Color, hit::{Hittable, HitRecord}};

pub struct Cube {
    pub min: Vec3,
    pub max: Vec3,
    pub color: Color,
}

// Axis-aligned (AABB) with slab method; computes face normal from entering face
impl Hittable for Cube {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        let inv = Vec3::new(1.0/ray.dir.x, 1.0/ray.dir.y, 1.0/ray.dir.z);

        let mut t0x = (self.min.x - ray.origin.x) * inv.x;
        let mut t1x = (self.max.x - ray.origin.x) * inv.x;
        if t0x > t1x { std::mem::swap(&mut t0x, &mut t1x); }

        let mut t0y = (self.min.y - ray.origin.y) * inv.y;
        let mut t1y = (self.max.y - ray.origin.y) * inv.y;
        if t0y > t1y { std::mem::swap(&mut t0y, &mut t1y); }

        let mut t0z = (self.min.z - ray.origin.z) * inv.z;
        let mut t1z = (self.max.z - ray.origin.z) * inv.z;
        if t0z > t1z { std::mem::swap(&mut t0z, &mut t1z); }

        let mut t_enter = t0x.max(t0y).max(t0z);
        let t_exit = t1x.min(t1y).min(t1z);

        if t_enter > t_exit || t_exit < t_min || t_enter > t_max { return None; }
        if t_enter < t_min { t_enter = t_min; }

        let p = ray.at(t_enter);
        // Determine normal by which slab we hit
        let eps = 1e-4;
        let n = if (p.x - self.min.x).abs() < eps { Vec3::new(-1.0, 0.0, 0.0) }
        else if (p.x - self.max.x).abs() < eps { Vec3::new( 1.0, 0.0, 0.0) }
        else if (p.y - self.min.y).abs() < eps { Vec3::new(0.0,-1.0, 0.0) }
        else if (p.y - self.max.y).abs() < eps { Vec3::new(0.0, 1.0, 0.0) }
        else if (p.z - self.min.z).abs() < eps { Vec3::new(0.0, 0.0,-1.0) }
        else { Vec3::new(0.0, 0.0, 1.0) };

        Some(HitRecord { t: t_enter, p, n, color: self.color })
    }
}
