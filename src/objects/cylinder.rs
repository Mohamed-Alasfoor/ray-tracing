use crate::{ray::Ray, vec3::Vec3, color::Color, hit::{Hittable, HitRecord}};

pub struct Cylinder {
    pub center: Vec3,   // axis-aligned along Y; center.xz used
    pub radius: f32,
    pub y_min: f32,
    pub y_max: f32,
    pub color: Color,
    pub caps: bool,     // include top/bottom caps if true
}

impl Hittable for Cylinder {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<HitRecord> {
        // Shift to cylinder local (x,z)
        let dx = ray.dir.x;
        let dz = ray.dir.z;
        let ox = ray.origin.x - self.center.x;
        let oz = ray.origin.z - self.center.z;

        let a = dx*dx + dz*dz;
        let b = 2.0*(ox*dx + oz*dz);
        let c = ox*ox + oz*oz - self.radius*self.radius;

        let mut best: Option<HitRecord> = None;

        // Side
        if a.abs() > 1e-8 {
            let disc = b*b - 4.0*a*c;
            if disc >= 0.0 {
                let s = disc.sqrt();
                for root in [(-b - s)/(2.0*a), (-b + s)/(2.0*a)] {
                    if root > t_min && root < t_max {
                        let p = ray.at(root);
                        if p.y >= self.y_min && p.y <= self.y_max {
                            let n = Vec3::new(p.x - self.center.x, 0.0, p.z - self.center.z).normalize();
                            best = Some(HitRecord { t: root, p, n, color: self.color });
                            break;
                        }
                    }
                }
            }
        }

        // Caps (optional): planes y=y_min and y=y_max with circle check
        if self.caps {
            for (ycap, ncap) in [(self.y_min, Vec3::new(0.0,-1.0,0.0)), (self.y_max, Vec3::new(0.0,1.0,0.0))] {
                let denom = ray.dir.y;
                if denom.abs() > 1e-6 {
                    let t = (ycap - ray.origin.y) / denom;
                    if t > t_min && t < t_max {
                        let p = ray.at(t);
                        let dx = p.x - self.center.x;
                        let dz = p.z - self.center.z;
                        if dx*dx + dz*dz <= self.radius*self.radius {
                            match best {
                                None => best = Some(HitRecord { t, p, n: ncap, color: self.color }),
                                Some(ref prev) if t < prev.t => best = Some(HitRecord { t, p, n: ncap, color: self.color }),
                                _ => {}
                            }
                        }
                    }
                }
            }
        }

        best
    }
}
