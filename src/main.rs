//
// EPITECH PROJECT, 2023
// main.rs
// File description:
// main
//

use raytracer::parameter::ParameterError;
use raytracer::parameter::get_params;
use raytracer::raytracer::init_raytracer;
use std::process::ExitCode;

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
