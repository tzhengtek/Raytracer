//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::lights::Lights;
use raytracer::lights::Point;
use raytracer::math::*;
use raytracer::render::*;
use raytracer::parser::*;
use raytracer::camera::*;
use raytracer::primitives::{Pixel, Plane, Sphere, Primitive};
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use raytracer::display::*;
use std::process::ExitCode;

#[derive(Clone)]
pub struct Parameters {
    file: String,
    display: bool,
    help: bool,
}

#[derive(PartialEq, Debug)]
pub enum ParameterError {
    TooManyParameters,
    NoFileGiven
}

pub fn init_pixels(width: i32, height: i32) -> Vec<Vec<Pixel>> {
    vec![std::iter::repeat(Pixel { r: 0, g: 0, b:0 }).take(width as usize).collect(); height as usize]
}

pub fn calculate_raytracer(y: usize, cam: Camera, s: Sphere, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, light: &Point) {
    // let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0}, 0.0);
    for x in 0..cam.width as usize {
        let mut r = cam.ray(x, y);
        let hit = s.hits(&mut r);
        match hit {
            Some(hitpoint) => {
                let hitpoint_to_light = Vector3D::create_vector(light.origin.x - hitpoint.x, light.origin.y - hitpoint.y, light.origin.z - hitpoint.z);
                let angle = hitpoint_to_light.get_incidence_angle(s.get_normal(hitpoint));
                let intensity: f64 = 1.0 - ((angle / 90.0) * (1.0 - light.ambient));
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: (255.0 * intensity) as u8, g: 0, b: 0 };
            },
            None => {
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
            }
        }
    }
}

pub fn calculate_raytracer_plane(y: usize, cam: Camera, s: Plane, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, light: Point) {
    // let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0}, 0.0);
    for x in 0..cam.width as usize {
        let mut r = cam.ray(x, y);
        let hit = s.hits(&mut r);
        match hit {
            Some(hitpoint) => {
                let hitpoint_to_light = Vector3D::create_vector(light.origin.x - hitpoint.x, light.origin.y - hitpoint.y, light.origin.z - hitpoint.z);
                let angle = hitpoint_to_light.get_incidence_angle(s.get_normal(hitpoint));
                let intensity: f64 = 1.0 - ((angle / 90.0) * (1.0 - light.ambient));
                // let intensity = 1.0;
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: (255.0 * intensity) as u8, g: 0, b: 0 };
            },
            None => {
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
            }
        }
    }
}

fn display_scene(scene: &Scene, params: Parameters) {
    let cam = Camera::create_camera(scene.camera.resolution.width, scene.camera.resolution.height, scene.camera.position, scene.camera.rotation, scene.camera.fov);
    // let s = Sphere::create_sphere(Point3D{ x: scene.primitives.spheres[0].position.x, y: scene.primitives.spheres[0].position.y, z: scene.primitives.spheres[0].position.z}, scene.primitives.spheres[0].r);
    let s = Sphere::create_sphere(Point3D { x: 0.0, y: 0.0, z: 10.0 }, 5.0, Pixel { r: 255, g: 0, b: 0 });
    let pixels = Arc::new(Mutex::new(init_pixels(cam.width, cam.height)));
    let nb_threads = scene.threads as i32;
    let mut threads = nb_threads;
    let mut handle_display = None;
    if params.display {
        handle_display = Some(display_thread(cam, Arc::clone(&pixels)));
        threads -= 1;
    }
    let handles = raytracer_threads(scene, s, cam, Arc::clone(&pixels), threads);
    for h in handles {
        h.join().unwrap();
    }
    print_ppm_header(cam.width, cam.height);
    print_pixels((*pixels).lock().unwrap());
    std::mem::drop(pixels);
    if handle_display.is_some() {
        handle_display.unwrap().join().unwrap();
    }
}

pub fn display_thread(cam: Camera, pixels: Arc<Mutex<Vec<Vec<Pixel>>>>) -> std::thread::JoinHandle<()> {
    let handle = thread::spawn(move || {
        let renderer = Renderer::new(cam, pixels);
        match renderer {
            Ok(r) => {
                let ret = r.run();
                match ret {
                    Ok(_) => {},
                    Err(_) => eprintln!("Rendering Error")
                }
            },
            Err(_) => eprintln!("Renderer initialisation Error")
        }
    });
    handle
}

pub fn raytracer_threads(scene: &Scene, s: Sphere, cam: Camera, pixels: Arc<Mutex<Vec<Vec<Pixel>>>>, threads: i32) -> Vec<std::thread::JoinHandle<()>> {
    let mut handles = vec![];
    for t in 0..threads {
        let pixels_shared = Arc::clone(&pixels);
        // let lights = scene.lights.clone();
        let lights: Point = Point { origin: Point3D { x: 0.0, y: 5.0, z: 6.5 }, color: Pixel { r: 255, g: 255, b: 255 }, ambient: 0.3 };
        let handle = thread::spawn( move || {
            let start = (cam.height / threads) * t;
            let end;
            if t == threads - 1 {
                end = (cam.height / threads) * (t + 1) + cam.height % threads;
            } else {
                end = (cam.height / threads) * (t + 1);
            }
            for y in start..end {
                // calculate_raytracer(y as usize, cam, s, pixels_shared.clone(), scene.lights);
                // calculate_raytracer_plane(y as usize, cam, plane, pixels_shared.clone(), scene.lights);

                calculate_raytracer(y as usize, cam, s, pixels_shared.clone(), &lights);
            }
        });
        handles.push(handle);
    }
    handles
}

pub fn get_params() -> Result<Parameters, ParameterError> {
    let args: Vec<String> = std::env::args().collect();
    let mut params = Parameters { file: "".to_string(), display: false, help: false};
    let mut count = 0;
    args.iter().for_each(|str| {
        if str == "-d" {
            params.display = true;
        } else if str == "--help" {
            params.help = true;
        } else if str.contains(".json") {
            params.file = (*str).clone();
            count += 1;
        }
    });
    if count > 1 {
        return Err(ParameterError::TooManyParameters)
    }
    if count == 0 {
        return Err(ParameterError::NoFileGiven)
    }
    Ok(params)
}

pub fn init_raytracer(params: Parameters) -> ExitCode {
    match configparser(&params.file) {
        Ok(scene) => {
            display_scene(&scene, params);
            // let cam = Camera::new(scene.camera.resolution.width, scene.camera.resolution.height);
            // // let s = Sphere::create_sphere(Point3D{ x: scene.primitives.spheres[0].position.x, y: scene.primitives.spheres[0].position.y, z: scene.primitives.spheres[0].position.z}, scene.primitives.spheres[0].r);
            // let s = Sphere::create_sphere(Point3D { x: 0.0, y: 0.0, z: 10.0 }, 5.0, Pixel { r: 255, g: 0, b: 0 });
            // let pixels = Arc::new(Mutex::new(init_pixels(cam.width, cam.height)));
            // let nb_threads = scene.threads as i32;
            // let mut threads = nb_threads;
            // let mut handle_display = None;
            // if params.display {
            //     handle_display = Some(display_thread(cam, Arc::clone(&pixels)));
            //     threads -= 1;
            // }
            // let handles = raytracer_threads(&scene, s, cam, Arc::clone(&pixels), threads);
            // for h in handles {
            //     h.join().unwrap();
            // }
            // print_ppm_header(cam.width, cam.height);
            // print_pixels((*pixels).lock().unwrap());
            // std::mem::drop(pixels);
            // if handle_display.is_some() {
            //     handle_display.unwrap().join().unwrap();
            // }
            ExitCode::SUCCESS
        },
        Err(error) => {
            eprintln!("{}", error);
            return ExitCode::from(84);
        }
    }
}

pub fn print_help() {
    println!("USAGE: ./raytracer <SCENE_FILE> [OPTION]\n");
    println!("\tSCENE_FILE: scene configuration");
    println!("\tOPTION:");
    println!("\t\t-d\tdisplay raytracer in real time");
}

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
