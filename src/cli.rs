use crate::vec3::Vec3;

#[derive(Clone, Copy, Debug)]
pub enum SceneId { A, B, C, D }

pub struct Args {
    // Preset selector (A–D)
    pub scene: SceneId,

    // Output
    pub w: usize,
    pub h: usize,

    // Lighting
    pub ambient: f32,

    // Camera overrides (optional)
    pub fov: Option<f32>,
    pub cam: Option<Vec3>,
    pub look: Option<Vec3>,

    // Custom scene (default objects) – if any are true, we build a custom scene
    pub add_sphere: bool,
    pub add_plane: bool,
    pub add_cube: bool,
    pub add_cylinder: bool,
    pub add_light: bool,
}

fn parse_vec3(s: &str) -> Option<Vec3> {
    let parts: Vec<_> = s.split(',').collect();
    if parts.len() != 3 { return None; }
    Some(Vec3::new(
        parts[0].trim().parse().ok()?,
        parts[1].trim().parse().ok()?,
        parts[2].trim().parse().ok()?,
    ))
}

pub fn parse_args() -> Args {
    let mut scene = SceneId::A;
    let mut w = 800usize;
    let mut h = 600usize;
    let mut ambient = 0.15f32;
    let mut fov: Option<f32> = None;
    let mut cam: Option<Vec3> = None;
    let mut look: Option<Vec3> = None;

    // custom scene flags (defaults off)
    let mut add_sphere = false;
    let mut add_plane = false;
    let mut add_cube = false;
    let mut add_cylinder = false;
    let mut add_light = false;

    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            // Preset scenes & core controls
            "--scene" => if let Some(v) = it.next() {
                scene = match v.as_str() {
                    "A"|"a" => SceneId::A,
                    "B"|"b" => SceneId::B,
                    "C"|"c" => SceneId::C,
                    "D"|"d" => SceneId::D,
                    _ => SceneId::A,
                };
            },
            "--w" => if let Some(v)=it.next(){ w = v.parse().unwrap_or(w); },
            "--h" => if let Some(v)=it.next(){ h = v.parse().unwrap_or(h); },
            "--ambient" => if let Some(v)=it.next(){ ambient = v.parse().unwrap_or(ambient); },

            // Camera overrides
            "--fov" => if let Some(v)=it.next(){ fov = v.parse().ok(); },
            "--cam" => if let Some(v)=it.next(){ cam = parse_vec3(&v); },
            "--look" => if let Some(v)=it.next(){ look = parse_vec3(&v); },

            // Custom scene default objects 
            "--sphere" => { add_sphere = true; },
            "--plane" => { add_plane = true; },
            "--cube" => { add_cube = true; },
            "--cylinder" => { add_cylinder = true; },
            "--light" => { add_light = true; },

            _ => {}
        }
    }

    Args {
        scene, w, h, ambient, fov, cam, look,
        add_sphere, add_plane, add_cube, add_cylinder, add_light,
    }
}
