//
// EPITECH PROJECT, 2023
// raytracer.rs
// File description:
// raytracer
//

use std::process::ExitCode;
use std::sync::{Arc, Mutex};
use std::thread;
use crate::camera::Camera;
use crate::display::display_scene;
use crate::lights::{Lights, LightAttribute};
use crate::math::{self, Vector3D};
use crate::math::Point3D;
use crate::parameter::Parameters;
use crate::parser::{Scene, configparser};
use crate::primitives::{Primitive, Pixel};

#[derive(Copy, Clone, Default)]
pub struct Ray {
    pub origin: math::Point3D,
    pub direction: math::Vector3D
}

impl Ray {
    pub fn create_ray(_origin: math::Point3D, _direction: math::Vector3D) -> Self {
        Self { origin: _origin, direction: _direction }
    }
}

fn calculate_hitpoint(x: usize, y: usize, hit: Option<Point3D>, object: Option<&Box<dyn Primitive + Send + Sync>>, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, lights: &Vec<Box<dyn Lights + Send + Sync>>, ambiant: LightAttribute) {
    match hit {
        Some(hitpoint) => {
            let mut intensity: f64 = 0.0;
            for light in lights {
                let hitpoint_to_light;
                match light.get_light_direction() {
                    Some(direction) => {
                        hitpoint_to_light = direction;
                    },
                    None => {
                        let point = light.get_light_origin();
                        hitpoint_to_light = Vector3D::create_vector(point.unwrap().x - hitpoint.x, point.unwrap().y - hitpoint.y, point.unwrap().z - hitpoint.z);
                                    // let Ka = 1.0; A DEGAGER
                                    // let Kd = 1.0;
                                    // let Ks = 1.0;
                                    // let shininessVal = 128.0;
                        
                                    // // Ambient
                                    // let ambientColor = Pixel {r: 52, g: 25, b: 0}; A DEGAGER
                        
                                    // // Light
                                    // let diffuseColor = Pixel {r: 193, g: 83, b: 199};
                                    // let specularColor = Pixel {r: 255, g: 255, b: 255};
                        
                                    // let normalInterp: Vector3D = s.get_normal(hitpoint);
                                    // let N = normalInterp.normalize();
                                    // let L = (pointLight.position - hitpoint).normalize();
                                    // let lambertian = f64::max(L.dot_product(N), 0.0);
                                    // let mut specular = 0.0;
                                    // if lambertian > 0.0 {
                                    //     let R = L.reflect(N);
                                    //     let V = Vector3D {
                                    //         x: cam.origin.x - hitpoint.x,
                                    //         y: cam.origin.y - hitpoint.y,
                                    //         z: cam.origin.z - hitpoint.z,
                                    //     };
                                    //     let specAngle = f64::max(R.normalize().dot_product(V.normalize()), 0.0);
                                    //     specular = f64::powf(specAngle, shininessVal);
                    },
                }








                let angle = hitpoint_to_light.get_incidence_angle(object.unwrap().get_normal(hitpoint));
                intensity += 1.0 - ((angle / 90.0) * (1.0 - ambiant.intensity));
            }
            let mut pixel = pixels_shared.lock().unwrap();
            (*pixel)[y][x] = Pixel { r: (object.unwrap().get_color().r as f64 * intensity) as u8, g: (object.unwrap().get_color().g as f64 * intensity) as u8 , b: (object.unwrap().get_color().b as f64 * intensity) as u8};
        },
        None => {
            let mut pixel = pixels_shared.lock().unwrap();
            (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
        }
    }
}



// for x in 0..cam.width as usize {
//     let r = cam.ray(x, y);
//     let hit = s.hits(r);
//     // let pointLight = PointLight::create_point_light(Point3D { x: 0.0, y: 10.0, z: 10.0 }, 1.0);
//     match hit {
//         Some(hitpoint) => {
//             // Primitive
//             let Ka = 1.0;
//             let Kd = 1.0;
//             let Ks = 1.0;
//             let shininessVal = 128.0;

//             let L = (pointLight.position - hitpoint).normalize();

//             // Ambient
//             let ambientColor = Pixel {r: 52, g: 25, b: 0};

//             // Light
//             let diffuseColor = Pixel {r: 193, g: 83, b: 199};
//             let specularColor = Pixel {r: 255, g: 255, b: 255};

//             let normalInterp: Vector3D = s.get_normal(hitpoint);
//             let N = normalInterp.normalize();
//             let lambertian = f64::max(L.dot_product(N), 0.0);
//             let mut specular = 0.0;
//             if lambertian > 0.0 {
//                 let R = L.reflect(N);
//                 let V = Vector3D {
//                     x: cam.origin.x - hitpoint.x,
//                     y: cam.origin.y - hitpoint.y,
//                     z: cam.origin.z - hitpoint.z,
//                 };
//                 let specAngle = f64::max(R.normalize().dot_product(V.normalize()), 0.0);
//                 specular = f64::powf(specAngle, shininessVal);
//             }
//             let color = Ka * ambientColor + Kd * lambertian * diffuseColor + Ks * specular * specularColor;
//             let mut pixel = pixels_shared.lock().unwrap();
//             (*pixel)[y][x] = color;
//         },
//         None => {
//             let mut pixel = pixels_shared.lock().unwrap();
//             (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
//         }

pub fn calculate_raytracer(y: usize, cam: Camera, primitives: &Vec<Box<dyn Primitive + Send + Sync>>, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, lights: &Vec<Box<dyn Lights + Send + Sync>>, ambiant: LightAttribute) {
    // let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0}, 0.0);
    for x in 0..cam.width as usize {
        let mut r = cam.ray(x, y);
        let mut hit = None;
        let mut object: Option<&Box<dyn Primitive + Send + Sync>> = None;
        for primitive in primitives {
            let tmp = primitive.hits(&mut r);
            match tmp {
                Some(hitpoint) => {
                    if hit.is_none() {
                        hit = tmp;
                        object = Some(primitive);
                    } else if hitpoint.distance(cam.origin) < hit.unwrap().distance(cam.origin) {
                        hit =  tmp;
                        object = Some(primitive);
                    }
                },
                None => {}
            }
        }
        calculate_hitpoint(x, y, hit, object, pixels_shared.clone(), lights, ambiant);
    }
}



pub fn raytracer_threads(scene: Scene, cam: Camera, pixels: Arc<Mutex<Vec<Vec<Pixel>>>>, threads: i32) -> Vec<std::thread::JoinHandle<()>> {
    let mut handles = vec![];
    let thread_scene = Arc::new(scene);
    for t in 0..threads {
        let pixels_shared = Arc::clone(&pixels);
        let scene_shared = Arc::clone(&thread_scene);
        let handle = thread::spawn( move || {
            let start = (cam.height / threads) * t;
            let end;
            if t == threads - 1 {
                end = (cam.height / threads) * (t + 1) + cam.height % threads;
            } else {
                end = (cam.height / threads) * (t + 1);
            }
            for y in start..end {
                calculate_raytracer(y as usize, cam,
                                    &scene_shared.primitives,
                                    pixels_shared.clone(),
                                    &scene_shared.lights,
                                    scene_shared.ambient);
            }
        });
        handles.push(handle);
    }
    handles
}

pub fn init_raytracer(params: Parameters) -> ExitCode {
    match configparser(&params.file) {
        Ok(scene) => {
            display_scene(scene, params);
            ExitCode::SUCCESS
        },
        Err(error) => {
            eprintln!("{}", error);
            return ExitCode::from(84);
        }
    }
}
