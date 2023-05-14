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
use crate::lights::{Lights};
use crate::math::{self, Vector3D, Vectorbuilder};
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

pub struct Raytracer {
    cam: Camera,
    pixels: Arc<Mutex<Vec<Vec<Pixel>>>>,
    scene: Arc<Scene>,
    threads: i32
}

impl Raytracer {
    pub fn new(cam: Camera, pixels: Arc<Mutex<Vec<Vec<Pixel>>>>, scene: Arc<Scene>, threads: i32) -> Self {
        Self {
            cam: cam,
            pixels: pixels,
            scene: scene,
            threads: threads
        }
    }

    pub fn run(&self, thread_nb: i32) {
        let start = (self.cam.height / self.threads) * thread_nb;
        let end;
        if thread_nb == self.threads - 1 {
            end = (self.cam.height / self.threads) * (thread_nb + 1) + self.cam.height % self.threads;
        } else {
            end = (self.cam.height / self.threads) * (thread_nb + 1);
        }
        for y in start..end {
            self.calculate(y);
        }
    }

    fn calculate(&self, y: i32) {
        for x in 0..self.cam.width as usize {
            let mut r = self.cam.ray(x, y as usize);
            let mut hit = None;
            let mut object: Option<&Box<dyn Primitive + Send + Sync>> = None;
            for primitive in &self.scene.primitives {
                let tmp = primitive.hits(&mut r);
                match tmp {
                    Some(hitpoint) => {
                        if hit.is_none() {
                            hit = tmp;
                            object = Some(primitive);
                        } else if hitpoint.distance(self.cam.origin) < hit.unwrap().distance(self.cam.origin) {
                            hit =  tmp;
                            object = Some(primitive);
                        }
                    },
                    None => {}
                }
            }
            match hit {
                Some(hitpoint) => {
                    self.calculate_color(x, y as usize, hitpoint, object);
                }
                None => {
                    let mut pixels = self.pixels.lock().unwrap();
                    (*pixels)[y as usize][x] = Pixel { r: 0, g: 0, b: 0 };
                }
            }
        }
    }

    fn calculate_color(&self, x: usize, y: usize, hitpoint: Point3D, object: Option<&Box<dyn Primitive + Send + Sync>>) {
        let object_color = object.unwrap().get_color();
        let mut color = Pixel {r: object_color.r, g: object_color.g, b: object_color.b};
        let mut count = 0;
        color =  self.scene.ambient.intensity * color + self.scene.ambient.intensity * self.scene.ambient.color;
        for light in &self.scene.lights {
            let tmp_color = self.process_light(light, hitpoint, object.unwrap(), color);
            if count == 0 {
                color = tmp_color;
            } else {
                color = self.pixel_mean(color, tmp_color);
            }
            count += 1;
        }
        let mut pixel = self.pixels.lock().unwrap();
        (*pixel)[y][x] = color;
    }

    fn process_light(&self, light: &Box<dyn Lights + Send + Sync>, hitpoint: Point3D, object: &Box<dyn Primitive + Send + Sync>, color: Pixel) -> Pixel {
        let tmp_color:Pixel;
        match light.get_light_direction() {
            Some(direction) => {
                tmp_color = self.process_directional_light(light, hitpoint, object, color, direction);
            },
            None => {
                tmp_color = self.process_point_light(light, hitpoint, object, color);
            }
        }
        tmp_color
    }

    fn process_directional_light(&self, light: &Box<dyn Lights + Send + Sync>, hitpoint: Point3D, object: &Box<dyn Primitive + Send + Sync>, color: Pixel, direction: Vector3D) -> Pixel {
        let object_color = object.get_color();
        let hitpoint_to_light = direction * -1.0;
        let mut tmp_color = self.scene.ambient.intensity * color + self.scene.ambient.intensity * self.scene.ambient.color;
        let normalized_hitpoint_to_light = hitpoint_to_light.normalize();

        let light_diffuse = light.get_light_diffuse();
        let normal: Vector3D = object.get_normal(hitpoint);
        let normalized_normal = normal.normalize();
        let lambertian = f64::max(normalized_hitpoint_to_light.dot_product(normalized_normal), 0.0);
        tmp_color = tmp_color + light_diffuse.intensity * lambertian * self.pixel_mean(light_diffuse.color, object_color);
        let ray_to_light = Ray { origin: hitpoint + hitpoint_to_light.normalize() * 0.001, direction: normalized_hitpoint_to_light };
        if self.is_hit_to_directional_light(&self.scene.primitives, ray_to_light) {
            tmp_color = self.pixel_mean(tmp_color, Pixel {r: 0, g: 0, b: 0});
        }
        tmp_color
    }

    fn is_hit_to_directional_light(&self, primitives: &Vec<Box<dyn Primitive + Send + Sync>>, mut ray: Ray) -> bool {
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

    fn process_point_light(&self, light: &Box<dyn Lights + Send + Sync>, hitpoint: Point3D, object: &Box<dyn Primitive + Send + Sync>, color: Pixel) -> Pixel {
        let object_color = object.get_color();
        let mut tmp_color = self.scene.ambient.intensity * color + self.scene.ambient.intensity * self.scene.ambient.color;
        let light_origin = light.get_light_origin().unwrap();
        let hitpoint_to_light = Vectorbuilder::new()
                                        .set_x(light_origin.x - hitpoint.x)
                                        .set_y(light_origin.y - hitpoint.y)
                                        .set_z(light_origin.z - hitpoint.z)
                                        .build();
        let normalized_hitpoint_to_light = hitpoint_to_light.normalize();
        let light_diffuse = light.get_light_diffuse();
        let light_specular = light.get_light_specular().unwrap();
        let normal: Vector3D = object.get_normal(hitpoint);
        let normalized_normal = normal.normalize();
        let lambertian = f64::max(normalized_hitpoint_to_light.dot_product(normalized_normal), 0.0);
        let mut specular = 0.0;
        if lambertian > 0.0 {
            let reflect = normalized_hitpoint_to_light.reflect(normalized_normal);
            let hitpoint_to_cam = Vectorbuilder::new()
                                        .set_x(self.cam.origin.x - hitpoint.x)
                                        .set_y(self.cam.origin.y - hitpoint.y)
                                        .set_z(self.cam.origin.z - hitpoint.z)
                                        .build();
            let specular_angle = f64::max(reflect.normalize().dot_product(hitpoint_to_cam.normalize()), 0.0);
            specular = f64::powf(specular_angle, object.get_shininess());
        }
        tmp_color = tmp_color + light_diffuse.intensity * lambertian * self.pixel_mean(light_diffuse.color, object_color) + light_specular.intensity * specular * self.pixel_mean(light_specular.color, object_color);
        let ray_to_light = Ray { origin: hitpoint + hitpoint_to_light.normalize() * 0.001, direction: hitpoint_to_light.normalize() };
        if self.is_hit_to_point_light(&self.scene.primitives, ray_to_light, &light) {
            tmp_color = self.pixel_mean(tmp_color, Pixel {r: 0, g: 0, b: 0});
        }
        tmp_color
    }

    fn is_hit_to_point_light(&self, primitives: &Vec<Box<dyn Primitive + Send + Sync>>, mut ray: Ray, light: &Box<dyn Lights + Send + Sync>) -> bool {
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

    fn pixel_mean(&self, p1: Pixel, p2: Pixel) -> Pixel {
        Pixel {
            r: ((p1.r as u16 + p2.r as u16) as f64 / 2.0) as u8,
            g: ((p1.g as u16 + p2.g as u16) as f64 / 2.0) as u8,
            b: ((p1.b as u16 + p2.b as u16) as f64 / 2.0) as u8,
        }
    }
}

pub fn raytracer_threads(scene: Scene, cam: Camera, pixels: Arc<Mutex<Vec<Vec<Pixel>>>>, threads: i32) -> Vec<std::thread::JoinHandle<()>> {
    let mut handles = vec![];
    let thread_scene = Arc::new(scene);
    for t in 0..threads {
        let pixels_shared = Arc::clone(&pixels);
        let scene_shared = Arc::clone(&thread_scene);
        let handle = thread::spawn( move || {
            let raytracer = Raytracer::new(cam, pixels_shared.clone(), scene_shared, threads);
            raytracer.run(t);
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
