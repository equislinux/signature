use super::file::{KeyPaths, encode_private, encode_public, key_paths};
use crate::encryption;
use age::secrecy::SecretString;
use ed25519_dalek::{SigningKey, VerifyingKey};
use std::fs;
use std::io;
use std::path::Path;
use zeroize::Zeroize;

pub fn generate_keypair(
    directory: &Path,
    name: &str,
    passphrase: SecretString,
) -> io::Result<(KeyPaths, VerifyingKey)> {
    let paths = key_paths(directory, name)?;
    if paths.private.exists() || paths.public.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "key file already exists",
        ));
    }

    let mut seed = [0_u8; 32];
    getrandom::fill(&mut seed)
        .map_err(|error| io::Error::other(format!("failed to read random data: {error}")))?;
    let signing_key = SigningKey::from_bytes(&seed);
    seed.zeroize();

    let mut secret = signing_key.to_bytes();
    let encrypted = encryption::encrypt(&secret, passphrase)?;
    secret.zeroize();

    let private_text = encode_private(&encrypted);
    let public_text = encode_public(&signing_key.verifying_key());

    crate::io_util::write_new(&paths.private, private_text.as_bytes(), Some(0o600))?;
    if let Err(error) =
        crate::io_util::write_new(&paths.public, public_text.as_bytes(), Some(0o644))
    {
        let _ = fs::remove_file(&paths.private);
        return Err(error);
    }

    Ok((paths, signing_key.verifying_key()))
}
