mod commands;
mod crypto;
mod png;

use std::{env, error::Error, fs::File, io, path::Path, process::ExitCode};

const USAGE: &str = "Usage:
  png-message inspect <image.png>
  png-message embed <image.png> <message.txt> <output.png>
  png-message extract <image.png>";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [command, path] if command.to_str() == Some("inspect") => {
            let result = File::open(path).and_then(png::inspect);
            match result {
                Ok(report) => {
                    println!(
                        "PNG header: {} × {} pixels",
                        report.dimensions.width, report.dimensions.height
                    );
                    println!(
                        "Extra data after IEND: {}",
                        if report.has_trailing_data {
                            "yes"
                        } else {
                            "no"
                        }
                    );
                    println!(
                        "png-message block: {}",
                        if report.has_message_block() {
                            "yes"
                        } else {
                            "no"
                        }
                    );
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    if error.kind() == io::ErrorKind::UnexpectedEof {
                        eprintln!("png-message: unexpected end of PNG file");
                    } else {
                        eprintln!("png-message: {error}");
                    }
                    ExitCode::FAILURE
                }
            }
        }
        [command, image, message, output] if command.to_str() == Some("embed") => finish(
            commands::embed(Path::new(image), Path::new(message), Path::new(output)),
        ),
        [command, image] if command.to_str() == Some("extract") => {
            finish(commands::extract(Path::new(image)))
        }
        [flag] if matches!(flag.to_str(), Some("--help" | "-h")) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn finish(result: Result<(), Box<dyn Error>>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("png-message: {error}");
            ExitCode::FAILURE
        }
    }
}
