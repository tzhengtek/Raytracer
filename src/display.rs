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
use crate::camera::*;
use crate::raytracer::Pixel;

pub struct Renderer {
    pixels: Arc<Mutex<Vec<Vec<Pixel>>>>,
    sdl_context: Sdl,
    canvas: Canvas<Window>,
}

// fn draw_pixel()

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
            self.canvas.present();
        }
        Ok(())
    }

    // fn display(mut self) -> Self {
    //     self
    // }
}
