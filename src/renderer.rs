use crate::{scene::Scene, ray::Ray, vec3::Vec3, color::Color};

pub fn trace(ray: &Ray, scene: &Scene) -> Color {
    let mut closest_t = f32::INFINITY;
    let mut rec = None;
    for obj in &scene.objects {
        if let Some(h) = obj.hit(ray, 0.001, closest_t) {
            closest_t = h.t;
            rec = Some(h);
        }
    }
    match rec {
        None => scene.background,
        Some(rec) => shade(rec.p, rec.n, rec.color, scene),
    }
}

fn shade(p: Vec3, n: Vec3, base: Color, scene: &Scene) -> Color {
    let mut col = base * scene.ambient;

    for light in &scene.lights {
        let to_l = light.position - p;
        let dist = to_l.length();
        let ldir = to_l / dist;

        // Shadow ray
        let eps = 1e-3;
        let shadow_ray = crate::ray::Ray::new(p + n * eps, ldir);
        let mut occluded = false;
        for obj in &scene.objects {
            if let Some(h) = obj.hit(&shadow_ray, 0.001, dist - 1e-3) {
                if h.t < dist { occluded = true; break; }
            }
        }
        if occluded { continue; }

        let lam = n.dot(ldir).max(0.0);
        let contrib = base.hadamard(light.color) * (light.intensity * lam);
        col = col + contrib;
    }

    col
}
