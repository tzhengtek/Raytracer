//
// EPITECH PROJECT, 2023
// parameter.rs
// File description:
// parameter
//

#[derive(Clone)]
pub struct Parameters {
    pub file: String,
    pub display: bool,
    pub help: bool,
}

#[derive(PartialEq, Debug)]
pub enum ParameterError {
    TooManyParameters,
    NoFileGiven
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
