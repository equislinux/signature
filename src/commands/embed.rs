use crate::limits::{MAX_CONTAINER_BYTES, MAX_MESSAGE_BYTES};
use crate::prompt::prompt_new_secret;
use crate::{encryption, io_util, messages};
use std::io;
use std::path::Path;

pub fn run(
    file: &Path,
    message: Option<&str>,
    message_file: Option<&Path>,
    output: &Path,
) -> io::Result<()> {
    let data = io_util::read_limited(file, MAX_CONTAINER_BYTES)?;
    let message = match (message, message_file) {
        (Some(text), None) => text.as_bytes().to_vec(),
        (None, Some(path)) => io_util::read_limited(path, MAX_MESSAGE_BYTES)?,
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "provide exactly one message source",
            ));
        }
    };
    if message.len() > MAX_MESSAGE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "message exceeds 64 KiB",
        ));
    }
    if messages::extract(&data)?.is_some() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "file already has an embedded message",
        ));
    }

    let password = prompt_new_secret("Password: ", "Confirm password: ")?;
    let encrypted = encryption::encrypt(&message, password)?;
    let copy = messages::embed(&data, &encrypted)?;
    if !messages::is_png(&data) {
        eprintln!(
            "warning: the message is appended as a trailer; strict formats may reject the output"
        );
    }

    io_util::write_new(output, &copy, None)?;
    println!("Encrypted message saved to {}", output.display());
    Ok(())
}
