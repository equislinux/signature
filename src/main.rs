use clap::Parser;
use signature_app::cli::{Cli, run};
use std::process::ExitCode;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("signature: {error}");
            ExitCode::FAILURE
        }
    }
}
