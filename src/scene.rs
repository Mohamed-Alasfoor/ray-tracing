use crate::{hit::Hittable, vec3::Vec3, light::PointLight};

pub struct Scene {
    pub objects: Vec<Box<dyn Hittable>>,
    pub lights: Vec<PointLight>,
    pub ambient: f32,
    pub background: Vec3,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            objects: vec![],
            lights: vec![],
            ambient: 0.15,
            background: Vec3::new(0.02, 0.02, 0.03),
        }
    }
    pub fn add_object<T: Hittable + 'static>(&mut self, obj: T) { self.objects.push(Box::new(obj)); }
    pub fn add_light(&mut self, l: PointLight) { self.lights.push(l); }
}
