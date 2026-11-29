mod png;

use std::{env, fs::File, io, process::ExitCode};

const USAGE: &str = "Usage: png-message inspect <image.png>";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (Some(command), Some(path), None) if command.to_str() == Some("inspect") => {
            let result = File::open(path).and_then(png::read_dimensions);
            match result {
                Ok(dimensions) => {
                    println!("PNG header: {} × {} pixels", dimensions.width, dimensions.height);
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    if error.kind() == io::ErrorKind::UnexpectedEof {
                        eprintln!("png-message: file is too short for a PNG header");
                    } else {
                        eprintln!("png-message: {error}");
                    }
                    ExitCode::FAILURE
                }
            }
        }
        (Some(flag), None, None) if matches!(flag.to_str(), Some("--help" | "-h")) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}
