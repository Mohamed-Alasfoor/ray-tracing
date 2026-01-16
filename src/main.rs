mod cli;
mod ppm;
mod vec3;
mod color;
mod ray;
mod hit;
mod camera;
mod light;
mod scene;
mod renderer;
mod objects { pub mod sphere; pub mod plane; pub mod cube; pub mod cylinder; }

use cli::{parse_args, SceneId};
use vec3::Vec3;
use color::to_u8;
use camera::Camera;
use light::PointLight;
use objects::{sphere::Sphere, plane::Plane, cube::Cube, cylinder::Cylinder};

fn build_scene(id: SceneId, ambient: f32) -> (scene::Scene, Camera) {
    let mut sc = scene::Scene::new();
    sc.ambient = ambient;

    match id {
        SceneId::A => {
            // Sphere only
            sc.background = Vec3::new(0.05, 0.05, 0.05);
            sc.add_object(Sphere { center: Vec3::new(0.0, 0.0, 0.0), radius: 1.0, color: Vec3::new(0.9, 0.2, 0.2) });
            sc.add_light(PointLight::white(Vec3::new(5.0, 5.0, 5.0), 1.2));
            let cam = Camera::new(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0,1.0,0.0), 60.0);
            (sc, cam)
        }
        SceneId::B => {
            // Plane + Cube, lower brightness
            sc.background = Vec3::new(0.04, 0.04, 0.05);
            sc.add_object(Plane { point: Vec3::new(0.0, -1.0, 0.0), normal: Vec3::new(0.0,1.0,0.0), color: Vec3::new(0.6,0.6,0.6) });
            sc.add_object(Cube { min: Vec3::new(-0.5,-1.0,-0.5), max: Vec3::new(0.5,0.0,0.5), color: Vec3::new(0.2,0.4,0.9) });
            sc.add_light(PointLight::white(Vec3::new(3.0, 4.0, 2.0), 0.8));
            let cam = Camera::new(Vec3::new(0.0, 0.5, 4.0), Vec3::new(0.0,-0.5,0.0), Vec3::new(0.0,1.0,0.0), 60.0);
            (sc, cam)
        }
        SceneId::C => {
            // One of each: plane, sphere, cube, cylinder
            sc.background = Vec3::new(0.03, 0.03, 0.04);
            sc.add_object(Plane { point: Vec3::new(0.0,-1.0,0.0), normal: Vec3::new(0.0,1.0,0.0), color: Vec3::new(0.65,0.65,0.65) });
            sc.add_object(Sphere { center: Vec3::new(-1.2, 0.0, 0.0), radius: 1.0, color: Vec3::new(0.9,0.2,0.2) });
            sc.add_object(Cube { min: Vec3::new(0.5,-1.0,-1.0), max: Vec3::new(1.5,0.0,0.0), color: Vec3::new(0.2,0.8,0.3) });
            sc.add_object(Cylinder { center: Vec3::new(0.0,-1.0,1.2), radius: 0.5, y_min: -1.0, y_max: 0.5, color: Vec3::new(0.9,0.85,0.2), caps: true });
            sc.add_light(PointLight::white(Vec3::new(4.0, 5.0, 3.0), 1.0));
            let cam = Camera::new(Vec3::new(2.0, 1.5, 5.5), Vec3::new(0.0,-0.2,0.5), Vec3::new(0.0,1.0,0.0), 60.0);
            (sc, cam)
        }
        SceneId::D => {
            // Same as C, different camera
            sc.background = Vec3::new(0.03, 0.03, 0.04);
            sc.add_object(Plane { point: Vec3::new(0.0,-1.0,0.0), normal: Vec3::new(0.0,1.0,0.0), color: Vec3::new(0.65,0.65,0.65) });
            sc.add_object(Sphere { center: Vec3::new(-1.2, 0.0, 0.0), radius: 1.0, color: Vec3::new(0.9,0.2,0.2) });
            sc.add_object(Cube { min: Vec3::new(0.5,-1.0,-1.0), max: Vec3::new(1.5,0.0,0.0), color: Vec3::new(0.2,0.8,0.3) });
            sc.add_object(Cylinder { center: Vec3::new(0.0,-1.0,1.2), radius: 0.5, y_min: -1.0, y_max: 0.5, color: Vec3::new(0.9,0.85,0.2), caps: true });
            sc.add_light(PointLight::white(Vec3::new(4.0, 5.0, 3.0), 1.0));
            let cam = Camera::new(
                Vec3::new(0.0, 8.0, 0.0),   // dramatic different view
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, -1.0),
                50.0
            );
            (sc, cam)
        }
    }
}

fn main() {
    let args = parse_args();

    //If the user want any default objects/lights, build a custom scene from them
    let (sc, cam) = if args.add_sphere || args.add_plane || args.add_cube || args.add_cylinder || args.add_light {
        let mut sc = scene::Scene::new();
        sc.ambient = args.ambient;
        sc.background = Vec3::new(0.02, 0.02, 0.03);

    // Default objects (added only if flags are present) — spaced so they don't intersect
    if args.add_plane {
    sc.add_object(Plane {
        point: Vec3::new(0.0, -1.0, 0.0),
        normal: Vec3::new(0.0, 1.0, 0.0),
        color: Vec3::new(0.65, 0.65, 0.65),
    });
}
    if args.add_sphere {
    // moved left so it's away from the cylinder
    sc.add_object(Sphere {
        center: Vec3::new(-1.2, 0.0, 0.0),
        radius: 1.0,
        color: Vec3::new(0.9, 0.2, 0.2),
    });
}
    if args.add_cube {
    // to the right and slightly forward
    sc.add_object(Cube {
        min: Vec3::new(0.5, -1.0, -1.0),
        max: Vec3::new(1.5,  0.0,  0.0),
        color: Vec3::new(0.2, 0.8, 0.3),
    });
}
    if args.add_cylinder {
    // in front on z axis, not touching the sphere
    sc.add_object(Cylinder {
        center: Vec3::new(0.0, -1.0, 1.2),
        radius: 0.5,
        y_min: -1.0,
        y_max: 0.5,
        color: Vec3::new(0.9, 0.85, 0.2),
        caps: true,
    });
}


        // Light: if none requested, add a default so scene isn't black
        if args.add_light {
            sc.add_light(PointLight::white(Vec3::new(5.0, 5.0, 5.0), 1.2));
        } else {
            sc.add_light(PointLight::white(Vec3::new(4.0, 5.0, 3.0), 1.0));
        }

        // Default camera (can be overridden via CLI)
        let mut cam = Camera::new(
            Vec3::new(2.0, 1.5, 5.5),
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            60.0,
        );
        if let Some(v) = args.cam  { cam.pos = v; }
        if let Some(v) = args.look { cam.look_at = v; }
        if let Some(v) = args.fov  { cam.vfov_deg = v; }

        (sc, cam)
    } else {
        // Otherwise use the standard presets A–D
        let (sc, mut cam) = build_scene(args.scene, args.ambient);
        if let Some(v) = args.cam  { cam.pos = v; }
        if let Some(v) = args.look { cam.look_at = v; }
        if let Some(v) = args.fov  { cam.vfov_deg = v; }
        (sc, cam)
    };

    // Render
    ppm::write_header(args.w, args.h);
    for j in 0..args.h {
        for i in 0..args.w {
            let ray = cam.ray_for(i, j, args.w, args.h);
            let c = renderer::trace(&ray, &sc);
            let (r, g, b) = to_u8(c);
            ppm::write_rgb(r, g, b);
        }
    }
}
