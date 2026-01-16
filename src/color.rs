use crate::vec3::Vec3;
pub type Color = Vec3;

pub fn to_u8(c: Color) -> (u8,u8,u8) {
    let c = c.clamp01();
    ((c.x*255.999) as u8, (c.y*255.999) as u8, (c.z*255.999) as u8)
}
