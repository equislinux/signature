use crate::{crypto, png};
use age::secrecy::{ExposeSecret, SecretString};
use std::error::Error;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;

const MAX_IMAGE_BYTES: usize = 64 * 1024 * 1024;
const MAX_MESSAGE_BYTES: usize = 64 * 1024;

pub fn embed(image: &Path, message: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let image = read_limited(image, MAX_IMAGE_BYTES)?;
    let message = read_limited(message, MAX_MESSAGE_BYTES)?;

    let password = read_password("Password: ")?;
    let confirmation = read_password("Confirm password: ")?;
    if password.expose_secret() != confirmation.expose_secret() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "passwords do not match").into());
    }

    let encrypted = crypto::encrypt(&message, password)?;
    let copy = png::embed_message(&image, &encrypted)?;
    if copy.len() > MAX_IMAGE_BYTES {
        return Err(
            io::Error::new(io::ErrorKind::InvalidInput, "output PNG exceeds 64 MiB").into(),
        );
    }

    let directory = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut staged = tempfile::NamedTempFile::new_in(directory)?;
    staged.write_all(&copy)?;
    staged.as_file().sync_all()?;
    staged.persist_noclobber(output)?;
    println!("Encrypted message saved to a new PNG.");
    Ok(())
}

pub fn extract(image: &Path) -> Result<(), Box<dyn Error>> {
    let image = read_limited(image, MAX_IMAGE_BYTES)?;
    let encrypted = png::encrypted_message(&image)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no png-message block found"))?;
    let password = read_password("Password: ")?;
    let message = crypto::decrypt(encrypted, password)?;
    io::stdout().lock().write_all(&message)?;
    Ok(())
}

fn read_limited(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    File::open(path)?
        .take((limit + 1) as u64)
        .read_to_end(&mut data)?;
    if data.len() > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "input file exceeds the size limit",
        ));
    }
    Ok(data)
}

fn read_password(prompt: &str) -> io::Result<SecretString> {
    let password = SecretString::from(rpassword::prompt_password(prompt)?);
    if password.expose_secret().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "password cannot be empty",
        ));
    }
    Ok(password)
}
