mod png;

use std::{env, fs::File, io, process::ExitCode};

const USAGE: &str = "Usage: png-message inspect <image.png>";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    match (args.next(), args.next(), args.next()) {
        (Some(command), Some(path), None) if command.to_str() == Some("inspect") => {
            let result = File::open(path).and_then(png::inspect);
            match result {
                Ok(report) => {
                    println!(
                        "PNG header: {} × {} pixels",
                        report.dimensions.width, report.dimensions.height
                    );
                    println!(
                        "Extra data after IEND: {}",
                        if report.has_trailing_data { "yes" } else { "no" }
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
