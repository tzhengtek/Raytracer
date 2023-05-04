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

use std::f64::consts::PI;
use std::fs::File;

fn main() {
    let cam = Camera::new();
    let s = Sphere::create_sphere(Point3D{x: 0.0 , y: 0.0 , z: 10.0}, 2.0);
    let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0 , y: 0.0 , z: 0.0});
    let file = create_ppm(1920, 1080);
    for y in (0..1080).rev() {
        for x in 0..1920 {
            // print!("{}, {}\n", x, y);
            let u:f64 = x as f64 / 1920.0;
            let v: f64 = y as f64 / 1080.0;
            let r = cam.ray(u, v);
            let hit = s.hits(r);
            match hit {
                None => write_pixel(&file, 0, 0, 255),
                Some(hitpoint) => {
                    let camera_to_hitpoint = Vector3D::create_vector(hitpoint.x - cam.origin.x, hitpoint.y - cam.origin.y, hitpoint.z - cam.origin.z);
                    let hitpoint_to_light = Vector3D::create_vector(light.position.x - hitpoint.x, light.position.y - hitpoint.y, light.position.z - hitpoint.z);
                    println!("{}", hitpoint.x);
                    println!("{}", hitpoint.y);
                    println!("{}", hitpoint.z);
                    let dot_result = camera_to_hitpoint.dot_product(s.get_normal(hitpoint));
                    println!("DOT RESULT : {}", dot_result);
                    let norm_res = camera_to_hitpoint.length() * s.get_normal(hitpoint).length();
                    println!("norm_res : {}", norm_res);
                    let result = ((dot_result / norm_res).acos()) * 180.0/PI;
                    println!("{}\n", result);
                },
            }
        }
    }
}