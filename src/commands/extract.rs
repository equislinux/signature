use crate::limits::MAX_CONTAINER_BYTES;
use crate::prompt::prompt_passphrase;
use crate::{encryption, io_util, messages};
use std::io::{self, Write};
use std::path::Path;

pub fn run(file: &Path) -> io::Result<()> {
    let data = io_util::read_limited(file, MAX_CONTAINER_BYTES)?;
    let encrypted = messages::extract(&data)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no embedded message found"))?;
    let password = prompt_passphrase("Password: ")?;
    let message = encryption::decrypt(encrypted, password)?;
    io::stdout().lock().write_all(&message)?;
    Ok(())
}
