//
// EPITECH PROJECT, 2023
// display.rs
// File description:
// display
//

use sdl2;
use sdl2::video::*;
use sdl2::render::*;
use sdl2::keyboard::Keycode;
use sdl2::event::*;
use sdl2::Sdl;
use sdl2::rect::Rect;
use sdl2::pixels::Color;
use std::error;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use crate::camera::*;
use crate::parameter::Parameters;
use crate::parser::Scene;
use crate::primitives::Pixel;
use crate::raytracer::raytracer_threads;
use crate::render::print_pixels;
use crate::render::print_ppm_header;

pub struct Renderer {
    pixels: Arc<Mutex<Vec<Vec<Pixel>>>>,
    sdl_context: Sdl,
    canvas: Canvas<Window>,
}

impl Renderer {
    pub fn new(cam: Camera, pixels: Arc<Mutex<Vec<Vec<Pixel>>>>) -> Result<Renderer, Box<dyn error::Error>> {
        let sdl_context = sdl2::init()?;
        let video_subsystem = sdl_context.video()?;
        let window = video_subsystem.window("Raytracer", cam.width as u32, cam.height as u32)
            .position_centered()
            .build()?;
        let canvas =  window.into_canvas().build()?;
        Ok(Renderer { pixels: pixels, sdl_context: sdl_context, canvas: canvas })
    }

    pub fn run(mut self) -> Result<(), Box<dyn error::Error>> {
        self.canvas.set_draw_color(Color::RGB(0, 0, 0));
        self.canvas.clear();
        self.canvas.present();
        let mut event_pump = self.sdl_context.event_pump()?;
        'running: loop {
            self.canvas.set_draw_color(Color::RGB(0, 0, 0));
            self.canvas.clear();
            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit {..} |
                    Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                        break 'running;
                    },
                    _ => {}
                }
            }
            self = self.display()?;
            self.canvas.present();
        }
        Ok(())
    }

    fn display(mut self) -> Result<Self, String> {
        let tmp = self.pixels.lock().unwrap();
        let pix = tmp.clone();
        std::mem::drop(tmp);
        for y in 0..pix.len() {
            for x in 0..pix[y].len() {
                let color = pix[y][x];
                self.canvas.set_draw_color(Color::RGB(color.r, color.g, color.b));
                self.canvas.fill_rect(Rect::new(x as i32, y as i32, 1, 1))?;
            }
        }
        Ok(self)
    }
}

fn init_pixels(width: i32, height: i32) -> Vec<Vec<Pixel>> {
    vec![std::iter::repeat(Pixel { r: 0, g: 0, b:0 }).take(width as usize).collect(); height as usize]
}

pub fn display_scene(scene: Scene, params: Parameters) {
    let cam = Camera::create_camera(scene.camera.resolution.width, scene.camera.resolution.height, scene.camera.position, scene.camera.rotation, scene.camera.fov);
    let pixels = Arc::new(Mutex::new(init_pixels(cam.width, cam.height)));
    let nb_threads = scene.threads as i32;
    let mut threads = nb_threads;
    let mut handle_display = None;
    if params.display {
        handle_display = Some(display_thread(cam, Arc::clone(&pixels)));
        threads -= 1;
    }
    let handles = raytracer_threads(scene, cam, Arc::clone(&pixels), threads);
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