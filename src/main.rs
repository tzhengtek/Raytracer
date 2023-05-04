//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::math::Point3D;
use raytracer::math::Vector3D;
use raytracer::parser::*;

fn main() {
    let point = Point3D::default();

    let point2 = Point3D::create_point(20.0, 43.0, 43.0);
    let mut _vector = Vector3D::create_vector(20.0, 43.0, 43.0);
    let mut _vector2 = Vector3D::create_vector(20.0, 43.0, 43.0);
    // println!(vector.length());
    println!("{}", _vector.x);
    println!("{}", _vector.y);
    println!("{}", _vector.z);
    _vector += _vector + _vector2;
    _vector -= (_vector + _vector2) - _vector;
    println!("{}", _vector.x);
    println!("{}", _vector.y);
    println!("{}", _vector.z);
    _vector *= 5.0;
    println!("{}", _vector.x);
    println!("{}", _vector.y);
    println!("{}", _vector.z);
    let _point3 = point2;
    println!("{}", point.x);
    println!("{}", point.y);
    println!("{}", point.z);
    println!("{}", point2.x);
    println!("Hello, world!");
    configparser("./scene.json".to_string());
}