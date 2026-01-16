use crate::{vec3::Vec3, ray::Ray};

// Camera = eye position, target point, up direction, and field of view
pub struct Camera {
    pub pos: Vec3,
    pub look_at: Vec3,
    pub up: Vec3,
    pub vfov_deg: f32,
}

impl Camera {
    pub fn new(pos: Vec3, look_at: Vec3, up: Vec3, vfov_deg: f32) -> Self {
        Self { pos, look_at, up, vfov_deg }
    }

    // Create a ray that goes through pixel (i, j)
    pub fn ray_for(&self, i: usize, j: usize, width: usize, height: usize) -> Ray {
        let w = (self.pos - self.look_at).normalize();   // forward
        let u = self.up.cross(w).normalize();           // right
        let v = w.cross(u);                             // up

        let aspect = width as f32 / height as f32;
        let theta = self.vfov_deg.to_radians();
        let half_h = (theta * 0.5).tan();
        let half_w = aspect * half_h;

        // Pixel normalized to [-1,1]
        let sx = (i as f32 + 0.5) / width as f32;
        let sy = (j as f32 + 0.5) / height as f32;
        let x = (2.0 * sx - 1.0) * half_w;
        let y = (1.0 - 2.0 * sy) * half_h;

        let dir = (u * x + v * y - w).normalize();
        Ray::new(self.pos, dir)
    }
}
