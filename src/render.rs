//
// EPITECH PROJECT, 2023
// render
// File description:
// render
//

use std::fs::File;
use std::io::Write;
use std::sync::MutexGuard;
use crate::primitives::Pixel;

pub fn print_pixels(pixels: MutexGuard<Vec<Vec<Pixel>>>) {
    let lock = std::io::stdout().lock();
    let mut w = std::io::BufWriter::new(lock);
    for y in 0..pixels.len() {
        for x in 0..pixels[y].len() {
            let p = pixels[y][x];
            let result = writeln!(w, "{} {} {}", p.r, p.g, p.b);
            match result {
                Ok(()) => (),
                Err(_e) => panic!("Unable to write in stdout"),
            }
        }
    }
}

pub fn print_ppm_header(width:i32, height:i32) {
    println!("P3\n{} {}\n255", width, height);
}

pub fn write_pixel(mut file: &File, pixel: Pixel) {
    let result = writeln!(file, "{} {} {}", pixel.r, pixel.g, pixel.b);
    match result {
        Ok(()) => return (),
        Err(_e) => panic!("Unbale to right pixel in file"),
    }
}

pub fn write_ppm_header(mut file:File, width:i32, height:i32) -> File {
    let result = writeln!(file, "P3\n{} {}\n255", width, height);
    match result {
        Ok(()) => return file,
        Err(_e) => panic!("Unable to initialize ppm image"),
    }
}

pub fn create_ppm(width:i32, height:i32) -> File {
    let result = File::create("test6.ppm");
    match result {
        Ok(file) => return write_ppm_header(file, width, height),
        Err(_e) => panic!("Unable to create ppm image"),
    };
}
