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

pub fn calculate_raytracer(y: usize, cam: Camera, s: Sphere, pixels_shared: Arc<Mutex<Vec<Vec<Pixel>>>>, light: Ligths) {
    // let light = AmbiantLight::create_ambiant_light(Point3D{x: 0.0, y: 0.0, z:0.0}, 0.0);
    for x in 0..cam.width as usize {
        let r = cam.ray(x, y);
        let hit = s.hits(r);
        let pointLight = PointLight::create_point_light(Point3D { x: 0.0, y: 10.0, z: 10.0 }, 1.0);
        match hit {
            Some(hitpoint) => {
                // Primitive
                let Ka = 1.0;
                let Kd = 1.0;
                let Ks = 1.0;
                let shininessVal = 128.0;

                // Ambient
                let ambientColor = Pixel {r: 52, g: 25, b: 0};

                // Light
                let diffuseColor = Pixel {r: 193, g: 83, b: 199};
                let specularColor = Pixel {r: 255, g: 255, b: 255};

                let normalInterp: Vector3D = s.get_normal(hitpoint);
                let N = normalInterp.normalize();
                let L = (pointLight.position - hitpoint).normalize();
                let lambertian = f64::max(L.dot_product(N), 0.0);
                let mut specular = 0.0;
                if lambertian > 0.0 {
                    let R = L.reflect(N);
                    let V = Vector3D {
                        x: cam.origin.x - hitpoint.x,
                        y: cam.origin.y - hitpoint.y,
                        z: cam.origin.z - hitpoint.z,
                    };
                    let specAngle = f64::max(R.normalize().dot_product(V.normalize()), 0.0);
                    specular = f64::powf(specAngle, shininessVal);
                }
                let color = Ka * ambientColor + Kd * lambertian * diffuseColor + Ks * specular * specularColor;
                let mut pixel = pixels_shared.lock().unwrap();
                (*pixel)[y][x] = color;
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
    let s = Sphere::create_sphere(Point3D{ x: _scene.primitives.spheres[0].position.x, y: _scene.primitives.spheres[0].position.y, z: _scene.primitives.spheres[0].position.z}, _scene.primitives.spheres[0].r, 0, 0, 0);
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
