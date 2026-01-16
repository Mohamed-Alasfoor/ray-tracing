use std::ops::{Add, Sub, Mul, Div, Neg};

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn dot(self, o: Vec3) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(self.y*o.z - self.z*o.y, self.z*o.x - self.x*o.z, self.x*o.y - self.y*o.x)
    }
    pub fn length(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Vec3 { let l = self.length(); if l>0.0 { self/l } else { self } }
    pub fn hadamard(self, o: Vec3) -> Vec3 { Vec3::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn clamp01(self) -> Vec3 {
        Vec3::new(self.x.max(0.0).min(1.0), self.y.max(0.0).min(1.0), self.z.max(0.0).min(1.0))
    }
}

impl Add for Vec3 { type Output=Vec3; fn add(self,r:Vec3)->Vec3{Vec3::new(self.x+r.x,self.y+r.y,self.z+r.z)}}
impl Sub for Vec3 { type Output=Vec3; fn sub(self,r:Vec3)->Vec3{Vec3::new(self.x-r.x,self.y-r.y,self.z-r.z)}}
impl Mul<f32> for Vec3 { type Output=Vec3; fn mul(self,s:f32)->Vec3{Vec3::new(self.x*s,self.y*s,self.z*s)}}
impl Div<f32> for Vec3 { type Output=Vec3; fn div(self,s:f32)->Vec3{Vec3::new(self.x/s,self.y/s,self.z/s)}}
impl Neg for Vec3 { type Output=Vec3; fn neg(self)->Vec3{Vec3::new(-self.x,-self.y,-self.z)}}
