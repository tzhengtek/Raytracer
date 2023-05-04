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

fn main() {
    let cam = Camera::new();
    let s = Sphere::create_sphere(Point3D{x: 3.0 , y: 0.0 , z: 10.0}, 2.0);
    print_ppm_header(1920, 1080);
    for y in (0..1080).rev() {
        for x in 0..1920 {
            // print!("{}, {}\n", x, y);
            let u:f64 = x as f64 / 1920.0;
            let v: f64 = y as f64 / 1080.0;
            let r = cam.ray(u, v);
            let hit = s.hits(r);
            match hit {
                None => print_pixel(0, 0, 255),
                _ => print_pixel(255, 0, 0)
            }
        }
    }
}