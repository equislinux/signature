use crate::prompt::prompt_passphrase;
use crate::signatures::{Mode, detached, embedded, internal};
use crate::{io_util, keys};
use std::io;
use std::path::Path;

pub fn run(file: &Path, key_path: &Path, output: &Path, mode: Mode) -> io::Result<()> {
    if matches!(mode, Mode::Internal) && internal::read_signature(file)?.is_some() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "file already has an embedded signature",
        ));
    }

    match mode {
        Mode::Detached => {
            let encrypted_key = keys::load_private(key_path)?;
            let passphrase = prompt_passphrase("Key passphrase: ")?;
            let signing_key = encrypted_key.decrypt(passphrase)?;
            let signature = detached::sign_file(file, &signing_key)?;
            io_util::write_new(output, signature.to_text().as_bytes(), None)?;
            println!("Detached signature written to {}", output.display());
            Ok(())
        }
        Mode::Internal => {
            let encrypted_key = keys::load_private(key_path)?;
            let passphrase = prompt_passphrase("Key passphrase: ")?;
            let signing_key = encrypted_key.decrypt(passphrase)?;
            let signature = internal::sign_file(file, &signing_key)?;
            internal::write_signed_file(file, output, &signature)?;
            println!("Embedded signature written to {}", output.display());
            Ok(())
        }
        Mode::Embedded => Err(embedded::not_implemented()),
    }
}
