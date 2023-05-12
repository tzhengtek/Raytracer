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

fn pixel_mean(p1: Pixel, p2: Pixel) -> Pixel {
    Pixel {
        r: ((p1.r as u16 + p2.r as u16) as f64 / 2.0) as u8,
        g: ((p1.g as u16 + p2.g as u16) as f64 / 2.0) as u8,
        b: ((p1.b as u16 + p2.b as u16) as f64 / 2.0) as u8,
    }
}

fn is_hit_to_point_light(primitives: &Vec<Box<dyn Primitive + Send + Sync>>, mut ray: Ray, light: &Box<dyn Lights + Send + Sync>) -> bool {
    for primitive in primitives {
        let tmp = primitive.hits(&mut ray);
        match tmp {
            Some(hitpoint) => {
                if ray.origin.distance(light.get_light_origin().unwrap()) > ray.origin.distance(hitpoint) {
                    return true;
                }
            }
            None => {}
        }
    }
    false
}

fn is_hit_to_directional_light(primitives: &Vec<Box<dyn Primitive + Send + Sync>>, mut ray: Ray) -> bool {
    for primitive in primitives {
        let tmp = primitive.hits(&mut ray);
        match tmp {
            Some(_) => {
                return true;
            }
            None => {}
        }
    }
    false
}

fn calculate_hitpoint(x: usize, y: usize, cam: Camera, hit: Option<Point3D>, object: Option<&Box<dyn Primitive + Send + Sync>>, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, lights: &Vec<Box<dyn Lights + Send + Sync>>, ambiant: LightAttribute, primitives: &Vec<Box<dyn Primitive + Send + Sync>>) {
    match hit {
        Some(hitpoint) => {
            let object_color = object.unwrap().get_color();
            let mut color = Pixel {r: object_color.r, g: object_color.g, b: object_color.b};
            let mut count = 0;
            color =  ambiant.intensity * color + ambiant.intensity * ambiant.color;
            for light in lights {
                let mut tmp_color = Pixel {r: object_color.r, g: object_color.g, b: object_color.b};
                let hitpoint_to_light;
                match light.get_light_direction() {
                    Some(direction) => {
                        hitpoint_to_light = direction * -1.0;
                        tmp_color = Pixel {r: object_color.r, g: object_color.g, b: object_color.b};
                        tmp_color = ambiant.intensity * color + ambiant.intensity * ambiant.color;
                        let normalized_hitpoint_to_light = hitpoint_to_light.normalize();

                        let light_diffuse = light.get_light_diffuse();
                        let normal: Vector3D = object.unwrap().get_normal(hitpoint);
                        let normalized_normal = normal.normalize();
                        let lambertian = f64::max(normalized_hitpoint_to_light.dot_product(normalized_normal), 0.0);
                        tmp_color = tmp_color + light_diffuse.intensity * lambertian * pixel_mean(light_diffuse.color, object_color);
                        let ray_to_light = Ray { origin: hitpoint + hitpoint_to_light.normalize() * 0.001, direction: normalized_hitpoint_to_light };
                        if is_hit_to_directional_light(primitives, ray_to_light) {
                            tmp_color = pixel_mean(tmp_color, Pixel {r: 0, g: 0, b: 0});
                        }
                    },
                    None => {
                        tmp_color = Pixel {r: object_color.r, g: object_color.g, b: object_color.b};
                        tmp_color = ambiant.intensity * color + ambiant.intensity * ambiant.color;
                        let light_origin = light.get_light_origin().unwrap();
                        hitpoint_to_light = Vector3D::create_vector(light_origin.x - hitpoint.x, light_origin.y - hitpoint.y, light_origin.z - hitpoint.z);
                        let normalized_hitpoint_to_light = hitpoint_to_light.normalize();
                        let light_diffuse = light.get_light_diffuse();
                        let light_specular = light.get_light_specular().unwrap();
                        let normal: Vector3D = object.unwrap().get_normal(hitpoint);
                        let normalized_normal = normal.normalize();
                        let lambertian = f64::max(normalized_hitpoint_to_light.dot_product(normalized_normal), 0.0);
                        let mut specular = 0.0;
                        if lambertian > 0.0 {
                            let reflect = normalized_hitpoint_to_light.reflect(normalized_normal);
                            let hitpoint_to_cam = Vector3D {
                                x: cam.origin.x - hitpoint.x,
                                y: cam.origin.y - hitpoint.y,
                                z: cam.origin.z - hitpoint.z,
                            };
                            let specular_angle = f64::max(reflect.normalize().dot_product(hitpoint_to_cam.normalize()), 0.0);
                            specular = f64::powf(specular_angle, object.unwrap().get_shininess());
                        }
                        tmp_color = tmp_color + light_diffuse.intensity * lambertian * pixel_mean(light_diffuse.color, object_color) + light_specular.intensity * specular * pixel_mean(light_specular.color, object_color);
                        let ray_to_light = Ray { origin: hitpoint + hitpoint_to_light.normalize() * 0.001, direction: hitpoint_to_light.normalize() };
                        if is_hit_to_point_light(primitives, ray_to_light, light) {
                            tmp_color = pixel_mean(tmp_color, Pixel {r: 0, g: 0, b: 0});
                        }
                    }
                }
                if count == 0 {
                    color = tmp_color;
                } else {
                    color = pixel_mean(color, tmp_color);
                }
                count += 1;
            }
            let mut pixel = pixels_shared.lock().unwrap();
            (*pixel)[y][x] = color;
        },
        None => {
            let mut pixel = pixels_shared.lock().unwrap();
            (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
        }
    }
}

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
        calculate_hitpoint(x, y, cam, hit, object, pixels_shared.clone(), lights, ambiant, primitives);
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
