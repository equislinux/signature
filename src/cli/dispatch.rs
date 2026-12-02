use super::args::{Cli, Command, MessageCommand, PngCommand};
use crate::commands;
use crate::formats::png;
use crate::signatures::Mode;
use std::error::Error;

pub fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    match cli.command {
        Command::Keygen(args) => commands::keygen::run(&args.output_dir, &args.name)?,
        Command::Sign(args) => {
            let mode: Mode = args.mode.into();
            let output = args.output.unwrap_or_else(|| match mode {
                Mode::Detached => commands::signature_path(&args.file),
                Mode::Internal | Mode::Embedded => commands::signed_path(&args.file),
            });
            commands::sign::run(&args.file, &args.key, &output, mode)?;
        }
        Command::Verify(args) => {
            commands::verify::run(&args.file, args.signature.as_deref(), args.key.as_deref())?;
        }
        Command::Message(args) => match args.command {
            MessageCommand::Embed(args) => commands::embed::run(
                &args.file,
                args.message.as_deref(),
                args.message_file.as_deref(),
                &args.output,
            )?,
            MessageCommand::Extract(args) => commands::extract::run(&args.file)?,
            MessageCommand::Png(args) => match args.command {
                PngCommand::Inspect { path } => png::commands::inspect(&path)?,
                PngCommand::Embed {
                    image,
                    message,
                    output,
                } => png::commands::embed(&image, &message, &output)?,
                PngCommand::Extract { image } => png::commands::extract(&image)?,
            },
        },
    }
    Ok(())
}
