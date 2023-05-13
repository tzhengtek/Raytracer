//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::parameter::ParameterError;
use raytracer::parameter::get_params;
use raytracer::raytracer::init_raytracer;
use std::process::ExitCode;
// use raytracer::primitives::*;
// use raytracer::math::*;

pub fn print_help() {
    println!("USAGE: ./raytracer <SCENE_FILE> [OPTION]\n");
    println!("\tSCENE_FILE: scene configuration");
    println!("\tOPTION:");
    println!("\t\t-d\tdisplay raytracer in real time");
}

// fn main() {
//     let sphere = Sphere::new()
//         .center(Point3D::create_point(0.0, 0.0, 0.0))
//         .radius(1.0)
//         .color(Pixel::create_pixel(255, 0, 0))
//         .shininess(0.5)
//         .build();

//     let plane = Plane::new()
//         .origin(Point3D::create_point(0.0, 0.0, 0.0))
//         .normal(Vector3D::create_vector(0.0, 1.0, 0.0))
//         .color(Pixel::create_pixel(0, 255, 0))
//         .shininess(0.8)
//         .build();

//     println!("Sphere: {:?}", sphere);
//     println!("Plane: {:?}", plane);
// }

fn main() -> ExitCode {
    let params = get_params();
    match params {
        Ok(p) => {
            if p.help {
                print_help();
                ExitCode::SUCCESS
            } else {
                init_raytracer(p)
            }
        },
        Err(err) => {
            match err {
                ParameterError::TooManyParameters => {
                    eprintln!("Too many parameters");
                    ExitCode::from(84)
                },
                ParameterError::NoFileGiven => {
                    eprintln!("No scene file was given");
                    ExitCode::from(84)
                },
            }
        }
    }
}
