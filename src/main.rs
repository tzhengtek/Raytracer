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

fn main() {
    let cam = Camera { origin: Point3D::default(), screen: Rectangle3D { origin: Point3D::default(), bottom_side: Vector3D { x: 1.0, y: 0.0, z: 0.0 }, left_side: Vector3D { x: 0.0, y: 1.0, z: 0.0 } }};
    let s = Sphere::create_sphere(Point3D{x: 0.0 , y: 0.0 , z: 0.0}, 1.0);
    print_ppm_header(1920, 1080);
    for y in (0..1080).rev() {
        for x in (0..1920).rev() {
            let u:f64 = x as f64 / 1920.0;
            let v: f64 = y as f64 / 1080.0;
            let r = cam.ray(u, v);
            if s.hits(r) {
                print_pixel(255, 0, 0);
            } else {
                print_pixel(0, 0, 255);
            }
        }
    }
}