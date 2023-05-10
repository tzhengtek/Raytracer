//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::raytracer::*;
use raytracer::math::*;
use raytracer::render::*;
use raytracer::parser::*;
use raytracer::camera::*;
// use raytracer::primitives::Primitive;
use std::thread;
use std::sync::Arc;
use std::sync::Mutex;

pub fn init_pixels(width: i16, height: i16) -> Vec<Vec<Pixel>> {
    vec![std::iter::repeat(Pixel { r: 0, g: 0, b:0 }).take(width as usize).collect(); height as usize]
}

pub fn calculate_raytracer(y: usize, cam: Camera, s: Sphere, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, light: Ligths) {
    // let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0}, 0.0);
    for x in 0..cam.width as usize {
        let r = cam.ray(x, y);
        let hit = s.hits(r);
        match hit {
            Some(hitpoint) => {
                let hitpoint_to_light = Vector3D::create_vector(light.points.x - hitpoint.x, light.points.y - hitpoint.y, light.points.z - hitpoint.z);
                let angle = hitpoint_to_light.get_incidence_angle(s.get_normal(hitpoint));
                let intensity: f64 = 1.0 - ((angle / 90.0) * (1.0 - light.ambient));
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: (255.0 * intensity) as u8, g: 0, b: 0 };
            },
            None => {
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
            }
        }
    }
}

pub fn calculate_raytracer_plane(y: usize, cam: Camera, s: Plane, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, light: Ligths) {
    // let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0}, 0.0);
    for x in 0..cam.width as usize {
        let r = cam.ray(x, y);
        let hit = s.hits(r);
        match hit {
            Some(hitpoint) => {
                let hitpoint_to_light = Vector3D::create_vector(light.points.x - hitpoint.x, light.points.y - hitpoint.y, light.points.z - hitpoint.z);
                let angle = hitpoint_to_light.get_incidence_angle(s.get_normal(hitpoint));
                let intensity: f64 = 1.0 - ((angle / 90.0) * (1.0 - light.ambient));
                // let intensity = 1.0;
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: (255.0 * intensity) as u8, g: 0, b: 0 };
            },
            None => {
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
            }
        }
    }
}

fn main() {
    let _scene: Scene = configparser("./scene.json".to_string());
    let cam = Camera::new(_scene.camera.resolution.width, _scene.camera.resolution.height);
    let plane = Plane::create_plane(Point3D {x: 0.0, y: -1.0, z: 0.0}, Vector3D { x: 0.0, y: 1.0, z: 0.0 }, Pixel { r: 255, g: 255, b: 255 });
    // let hit = plane.hits(Ray { origin: Point3D {x: 0.0, y: 3.0, z: 0.0}, direction : Vector3D {x: 0.0, y: -1.0, z: 0.0} });
    // match hit {
    //     Some(hitpoint) => println!("{}", hitpoint.z),
    //     None => println!("None")
    // }
    let s = Sphere::create_sphere(Point3D{ x: _scene.primitives.spheres[0].position.x, y: _scene.primitives.spheres[0].position.y, z: _scene.primitives.spheres[0].position.z}, _scene.primitives.spheres[0].r);
    let pixels = Arc::new(Mutex::new(init_pixels(1920, 1080)));
    let nb_threads = 8;
    let mut handles = vec![];
    for t in 0..nb_threads {
        let pixels_shared = Arc::clone(&pixels);
        let handle = thread::spawn( move || {
            let start = (cam.height / nb_threads) * t;
            let end;
            if t == nb_threads - 1 {
                end = (cam.height / nb_threads) * (t + 1) + cam.height % nb_threads;
            } else {
                end = (cam.height / nb_threads) * (t + 1);
            }
            for y in start..end {
                calculate_raytracer(y as usize, cam, s, pixels_shared.clone(), _scene.lights);
                calculate_raytracer_plane(y as usize, cam, plane, pixels_shared.clone(), _scene.lights);
            }
        });
        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }
    print_ppm_header(1920, 1080);
    print_pixels((*pixels).lock().unwrap());
}
