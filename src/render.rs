//
// EPITECH PROJECT, 2023
// render
// File description:
// render
//

use std::fs::File;
use std::io::Write;

pub fn print_pixel(r:u8, g:u8, b:u8) {
    println!("{} {} {}", r, g, b);
}

pub fn print_ppm_header(width:i16, height:i16) {
    println!("P3\n{} {}\n255", width, height);
}

pub fn write_pixel(mut file: &File, r:u8, g:u8, b:u8) {
    let result = writeln!(file, "{} {} {}", r, g, b);
    match result {
        Ok(()) => return (),
        Err(_e) => panic!("Unbale to right pixel in file"),
    }
}

pub fn write_ppm_header(mut file:File, width:i16, height:i16) -> File {
    let result = writeln!(file, "P3\n{} {}\n255", width, height);
    match result {
        Ok(()) => return file,
        Err(_e) => panic!("Unable to initialize ppm image"),
    }
}

pub fn create_ppm(width:i16, height:i16) -> File {
    let result = File::create("render.ppm");
    match result {
        Ok(file) => return write_ppm_header(file, width, height),
        Err(_e) => panic!("Unable to create ppm image"),
    };
}
