use crate::vec3::Vec3;

#[derive(Clone, Copy)]
pub struct PointLight {
    pub position: Vec3,
    pub intensity: f32,
    pub color: Vec3,
}

impl PointLight {
    pub fn white(position: Vec3, intensity: f32) -> Self {
        Self { position, intensity, color: Vec3::new(1.0, 1.0, 1.0) }
    }
}
