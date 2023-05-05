//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::raytracer::*;
use raytracer::math::Point3D;
use raytracer::math::Vector3D;
use raytracer::render::*;
use raytracer::parser::*;
use std::thread;
use std::sync::Arc;
use std::sync::Mutex;

pub fn init_pixels(width: i16, height: i16) -> Vec<Vec<Pixel>> {
    vec![std::iter::repeat(Pixel { r: 0, g: 0, b:0 }).take(width as usize).collect(); height as usize]
}
pub fn calculate_raytracer(y: usize, cam: Camera, s: Sphere, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>) {
    let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0});
    for x in 0..cam.width as usize {
        let r = cam.ray(x, y);
        let hit = s.hits(r);
        match hit {
            Some(hitpoint) => {
                // let camera_to_hitpoint = Vector3D::create_vector(hitpoint.x - cam.origin.x, hitpoint.y - cam.origin.y, hitpoint.z - cam.origin.z);
                let hitpoint_to_light = Vector3D::create_vector(light.position.x - hitpoint.x, light.position.y - hitpoint.y, light.position.z - hitpoint.z);
                let angle = hitpoint_to_light.get_incidence_angle(s.get_normal(hitpoint));
                let intensity: f64 = angle / 90.0;
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: (255.0 * (1.0 - intensity)) as u8, g: 0, b: 0 };
            },
            None => {
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: 255, g: 255, b: 255 };
            }
        }
    }
}

fn main() {
    let _scene: Scene = configparser("./scene.json".to_string());
    let cam = Camera::new(_scene.camera.resolution.width, _scene.camera.resolution.height);
    let s = Sphere::create_sphere(Point3D{ x: _scene.primitives.spheres[0].position.x, y: _scene.primitives.spheres[0].position.y, z: _scene.primitives.spheres[0].position.y}, _scene.primitives.spheres[0].r);
    let pixels = Arc::new(Mutex::new(init_pixels(1920, 1080)));
    let mut handles = vec![];
    for y in 0..(*pixels).lock().unwrap().len() {
        let pixels_shared = Arc::clone(&pixels);
        let handle = thread::spawn( move || {
            calculate_raytracer(y, cam, s, pixels_shared);
        });
        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }
    print_ppm_header(1920, 1080);
    print_pixels((*pixels).lock().unwrap());
}
