//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::math::*;
use raytracer::parser::*;
use raytracer::camera::*;
use raytracer::primitives::{Pixel, Plane, Sphere, Primitive};
use raytracer::render::print_pixels;
use raytracer::render::print_ppm_header;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;

pub fn init_pixels(width: i16, height: i16) -> Vec<Vec<Pixel>> {
    vec![std::iter::repeat(Pixel { r: 0, g: 0, b:0 }).take(width as usize).collect(); height as usize]
}

pub fn calculate_raytracer(y: usize, cam: Camera, s: Sphere, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, light: Ligths) {
    for x in 0..cam.width as usize {
        let mut r = cam.ray(x, y);
        let hit = s.hits(&mut r);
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
        let mut r = cam.ray(x, y);
        let hit = s.hits(&mut r);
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

fn display_scene(scene: Scene) {
    let cam = Camera::new(scene.camera.resolution.width, scene.camera.resolution.height);
    // let plane = Plane::create_plane(Point3D {x: 0.0, y: -1.0, z: 0.0}, Vector3D { x: 0.0, y: 1.0, z: 0.0 }, Pixel { r: 255, g: 255, b: 255 });
    // let s = Sphere::create_sphere(Point3D{ x: scene.primitives.spheres[0].position.x, y: scene.primitives.spheres[0].position.y, z: scene.primitives.spheres[0].position.z}, scene.primitives.spheres[0].r);
    let s = Sphere::create_sphere(Point3D {x: 0.0, y: 0.0, z: 10.0}, 5.0, Pixel { r: 155, g: 0, b: 0 });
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
                calculate_raytracer(y as usize, cam, s, pixels_shared.clone(), scene.lights);
                // calculate_raytracer_plane(y as usize, cam, plane, pixels_shared.clone(), scene.lights);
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

fn main() {
    match configparser("./scene.json".to_string()) {
        Ok(scene) => display_scene(scene),
        Err(error) => eprintln!("{}", error),
    }
}
