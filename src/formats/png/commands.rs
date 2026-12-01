use super::{embed_message, encrypted_message, inspect as inspect_png};
use crate::limits::{MAX_CONTAINER_BYTES, MAX_MESSAGE_BYTES};
use crate::prompt::{prompt_new_secret, prompt_passphrase};
use crate::{encryption, io_util};
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

pub fn inspect(path: &Path) -> io::Result<()> {
    let report = File::open(path).and_then(inspect_png).map_err(|error| {
        if error.kind() == io::ErrorKind::UnexpectedEof {
            io::Error::new(io::ErrorKind::UnexpectedEof, "unexpected end of PNG file")
        } else {
            error
        }
    })?;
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
    Ok(())
}

pub fn embed(image: &Path, message: &Path, output: &Path) -> io::Result<()> {
    let image = io_util::read_limited(image, MAX_CONTAINER_BYTES)?;
    let message = io_util::read_limited(message, MAX_MESSAGE_BYTES)?;

    let password = prompt_new_secret("Password: ", "Confirm password: ")?;
    let encrypted = encryption::encrypt(&message, password)?;
    let copy = embed_message(&image, &encrypted)?;
    if copy.len() > MAX_CONTAINER_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "output PNG exceeds 64 MiB",
        ));
    }

    io_util::write_new(output, &copy, None)?;
    println!("Encrypted message saved to a new PNG.");
    Ok(())
}

pub fn extract(image: &Path) -> io::Result<()> {
    let image = io_util::read_limited(image, MAX_CONTAINER_BYTES)?;
    let encrypted = encrypted_message(&image)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no png-message block found"))?;
    let password = prompt_passphrase("Password: ")?;
    let message = encryption::decrypt(encrypted, password)?;
    io::stdout().lock().write_all(&message)?;
    Ok(())
}
