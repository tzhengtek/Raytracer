//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::raytracer::*;
use raytracer::math::Point3D;
use raytracer::math::Vector3D;
use raytracer::parser::*;
use raytracer::render::*;
use std::process::exit;
use std::thread;
use std::sync::Arc;
use std::sync::Mutex;

pub fn init_pixels(width: i16, height: i16) -> Vec<Vec<Pixel>> {
    vec![std::iter::repeat(Pixel { r: 0, g: 0, b:0 }).take(width as usize).collect(); height as usize]
}
pub fn calculate_raytracer(y: usize, cam: Camera, s: Sphere, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>) {
    let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0});
    let pixels = pixels_shared.lock().unwrap();
    let height = pixels.len();
    let width = pixels[y].len();
    std::mem::drop(pixels);
    for x in 0..width {
        let u:f64 = x as f64 / width as f64;
        let v: f64 = y as f64 / height as f64;
        let r = cam.ray(u, v);
        let hit = s.hits(r);
        match hit {
            Some(hitpoint) => {
                // let camera_to_hitpoint = Vector3D::create_vector(hitpoint.x - cam.origin.x, hitpoint.y - cam.origin.y, hitpoint.z - cam.origin.z);
                // let hitpoint_to_light = Vector3D::create_vector(light.position.x - hitpoint.x, light.position.y - hitpoint.y, light.position.z - hitpoint.z);
                // let angle = hitpoint_to_light.get_incidence_angle(s.get_normal(hitpoint));
                // let intensity: f64 = angle / 90.0;
                let intensity = 0.0;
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
    let cam = Camera::new();
    let s = Sphere::create_sphere(Point3D{ x: 6.0, y: 0.0, z: 10.0}, 2.5);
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
    // (*pixels).lock().unwrap().iter().for_each(|line| line.iter().for_each(|p| print_pixel(lock, *p)));
    // let file = create_ppm(15360, 8640);
    // (*pixels).lock().unwrap().iter().for_each(|line| line.iter().for_each(|p| write_pixel(&file, *p)));
}
