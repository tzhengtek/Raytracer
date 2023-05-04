//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::raytracer::*;
use raytracer::math::Point3D;
// use raytracer::math::Vector3D;
use raytracer::render::*;
use std::thread;
use std::sync::Arc;
use std::sync::Mutex;

pub fn init_pixels(width: i16, height: i16) -> Vec<Vec<Pixel>> {
    vec![std::iter::repeat(Pixel { r: 0, g: 0, b:0 }).take(width as usize).collect(); height as usize]
}

// pub fn calculate_raytracer(cam: Camera, s: Sphere, mut pixels: Vec<Vec<Pixel>>) {
// }

fn main() {
    let cam = Camera::new();
    let s = Sphere::create_sphere(Point3D{x: 0.0 , y: 0.0 , z: 10.0}, 1.5);
    let pixels = Arc::new(Mutex::new(init_pixels(1920, 1080)));
    let mut handles = vec![];
    for y in 0..1080 {
        let pixels_shared = Arc::clone(&pixels);
        let handle = thread::spawn( move || {
            for x in 0..1920 {
                let u:f64 = x as f64 / 1920.0;
                let v: f64 = y as f64 / 1080.0;
                let r = cam.ray(u, v);
                let mut pixel = pixels_shared.lock().unwrap();
                if s.hits(r) {
                    (*pixel)[y][x] = Pixel { r: 255, g: 0, b: 0 };
                } else {
                    (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 255 };
                }
            }
        });
        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }
    print_ppm_header(1920, 1080);
    (*pixels).lock().unwrap().iter().for_each(|line| line.iter().for_each(|p| print_pixel(*p)));
}

// fn main() {
//     let cam = Camera::new();
//     let s = Sphere::create_sphere(Point3D{x: 0.0 , y: 0.0 , z: 10.0}, 1.5);
//     let pixels = Arc::new(Mutex::new(init_pixels(1920, 1080)));
//     let mut handles = vec![];
//     for i in 0..4 {
//         let pixels_shared = Arc::clone(&pixels);
//         let handle = thread::spawn( move || {
//             for y in 0..1080/4*(i+1) {
//                 for x in 0..1920 {
//                     // print!("{}, {}\n", x, y);
//                     let u:f64 = x as f64 / 1920.0;
//                     let v: f64 = y as f64 / 1080.0;
//                     let r = cam.ray(u, v);
//                     // print!("{}, {}, {}\n", r.direction.x, r.direction.y, r.direction.z);
//                     let mut pixel = pixels_shared.lock().unwrap();
//                     if s.hits(r) {
//                         (*pixel)[y][x] = Pixel { r: 255, g: 0, b: 0 };
//                     } else {
//                         (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 255 };
//                     }
//                 }
//             }
//         });
//         handles.push(handle);
//     }
//     for h in handles {
//         h.join().unwrap();
//     }
//     print_ppm_header(1920, 1080);
//     (*pixels).lock().unwrap().iter().for_each(|line| line.iter().for_each(|p| print_pixel(*p)));
// }
