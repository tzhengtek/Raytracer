//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::raytracer::*;
use raytracer::math::*;
use raytracer::render::*;
use raytracer::parser::*;
use raytracer::camera::*;
use std::thread;
use std::sync::Arc;
use std::sync::Mutex;

pub fn init_pixels(width: i32, height: i32) -> Vec<Vec<Pixel>> {
    vec![std::iter::repeat(Pixel { r: 0, g: 0, b:0 }).take(width as usize).collect(); height as usize]
}


pub fn min(a: f64, b: f64) -> f64 {
    if b < a {
        return a;
    }
    return b;
}

pub fn strength(light: PointLight, point: Point3D) -> f64 {
    let radius = 10;
    let dist = (light.position - point).normalize();
    let out = light.intensity * min(radius * radius / (dist*dist), 1)
    return out;
}

pub fn calculate_raytracer(y: usize, cam: Camera, s: Sphere, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, light: Ligths) {
    // let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0}, 0.0);
    for x in 0..cam.width as usize {
        let r = cam.ray(x, y);
        let hit = s.hits(r);
        let pointLight = PointLight::create_point_light(Point3D { x: 1.0, y: 0.0, z: 10.0 }, 0.5);
        // let ambiantLight = AmbiantLight::create_ambiant_light(0.5);
        // let directionalLight = DirectionalLight::create_directional_light(Vector3D { x: 1.0, y: 0.0, z: 10.0 }, 0.5, 255, 255, 255);
        match hit {
            Some(hitpoint) => {
                let normal = s.get_normal(hitpoint);
                let hitpoint_to_light = Vector3D::create_vector(pointLight.position.x - hitpoint.x, pointLight.position.y - hitpoint.y, pointLight.position.z - hitpoint.z);
                let mut r = normal - hitpoint_to_light;
                r.x = r.x * 2.0;
                r.y = r.y * 2.0;
                r.z = r.z * 2.0;
                r = r.normalize();

                let l_intensity = Vector3D { x: 255.0, y: 255.0, z: 255.0 } * strength(hitpoint);

                // let hitpoint_towards_light =  (-1.0) * directionalLight.direction;
                // let angle = hitpoint_towards_light.get_incidence_angle(s.get_normal(hitpoint));
                // let intensity: f64 = 1.0 - ((angle / 90.0) * (1.0 - directionalLight.intensity));
                // let final_r = ((s.r as f64) * ambiantLight.intensity) as u8;
                // let final_g = ((s.g as f64) * ambiantLight.intensity) as u8;
                // let final_b = ((s.b as f64) * ambiantLight.intensity) as u8;
                // final_r = (final_r + directionalLight.r) / 2;
                // final_r =  ((((s.r as f64) / 255.0) * ((directionalLight.r as f64) / 255.0)) * intensity * 255.0) as u8;
                // final_g = ((((s.g as f64) / 255.0) * ((directionalLight.g as f64) / 255.0)) * intensity * 255.0) as u8;
                // final_b = ((((s.b as f64) / 255.0) * ((directionalLight.b as f64) / 255.0)) * intensity * 255.0) as u8;
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
            },
            None => {
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = Pixel { r: 0, g: 0, b: 0 };
            }
        }
    }
}

fn main() {
    let _scene: Scene = configparser("./scene.json".to_string());
    let cam = Camera::new(_scene.camera.resolution.width, _scene.camera.resolution.height);
    let s = Sphere::create_sphere(Point3D{ x: _scene.primitives.spheres[0].position.x, y: _scene.primitives.spheres[0].position.y, z: _scene.primitives.spheres[0].position.z}, _scene.primitives.spheres[0].r, 255, 0, 0);
    let pixels = Arc::new(Mutex::new(init_pixels(cam.width, cam.height)));
    let nb_threads = 8;
    let mut handles = vec![];
    for t in 0..nb_threads {
        let pixels_shared = Arc::clone(&pixels);
        let handle = thread::spawn( move || {
            let start = (cam.height / nb_threads) * t;
            let end;
            if t == nb_threads - 1 {
                end = (cam.height / nb_threads) * (t + 1) + cam.height % nb_threads;
            } else {
                end = (cam.height / nb_threads) * (t + 1);
            }
            for y in start..end {
                calculate_raytracer(y as usize, cam, s, pixels_shared.clone(), _scene.lights);
            }
        });
        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }
    print_ppm_header(cam.width, cam.height);
    print_pixels((*pixels).lock().unwrap());
}
