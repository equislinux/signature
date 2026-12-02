use crate::encryption;
use age::secrecy::SecretString;
use ed25519_dalek::{SigningKey, VerifyingKey};
use std::io;
use std::path::{Path, PathBuf};
use zeroize::Zeroize;

const PRIVATE_HEADER: &str = "signature-private-key-v1";
const PUBLIC_HEADER: &str = "signature-public-key-v1";
const MAX_KEY_FILE_BYTES: usize = 64 * 1024;

#[derive(Debug)]
pub struct KeyPaths {
    pub private: PathBuf,
    pub public: PathBuf,
}

pub struct EncryptedPrivateKey(Vec<u8>);

impl EncryptedPrivateKey {
    pub fn decrypt(self, passphrase: SecretString) -> io::Result<SigningKey> {
        let mut plaintext = encryption::decrypt(&self.0, passphrase)?;
        if plaintext.len() != 32 {
            plaintext.zeroize();
            return Err(invalid("invalid private key material"));
        }

        let mut seed = [0_u8; 32];
        seed.copy_from_slice(&plaintext);
        plaintext.zeroize();
        let signing_key = SigningKey::from_bytes(&seed);
        seed.zeroize();
        Ok(signing_key)
    }
}

pub fn load_private(path: &Path) -> io::Result<EncryptedPrivateKey> {
    let text = crate::io_util::read_text_limited(path, MAX_KEY_FILE_BYTES)?;
    let mut lines = text.lines();
    if lines.next() != Some(PRIVATE_HEADER) {
        return Err(invalid("unrecognized private key file"));
    }
    let payload = lines
        .next()
        .ok_or_else(|| invalid("private key file is missing data"))?;
    if lines.any(|line| !line.trim().is_empty()) {
        return Err(invalid("private key file has unexpected data"));
    }
    let encrypted =
        hex::decode(payload.trim()).map_err(|_| invalid("invalid private key encoding"))?;
    if encrypted.is_empty() {
        return Err(invalid("private key file is empty"));
    }
    Ok(EncryptedPrivateKey(encrypted))
}

pub fn load_public(path: &Path) -> io::Result<VerifyingKey> {
    let text = crate::io_util::read_text_limited(path, MAX_KEY_FILE_BYTES)?;
    let mut lines = text.lines();
    if lines.next() != Some(PUBLIC_HEADER) {
        return Err(invalid("unrecognized public key file"));
    }
    let payload = lines
        .next()
        .ok_or_else(|| invalid("public key file is missing data"))?;
    if lines.any(|line| !line.trim().is_empty()) {
        return Err(invalid("public key file has unexpected data"));
    }
    let bytes = hex::decode(payload.trim()).map_err(|_| invalid("invalid public key encoding"))?;
    let bytes: [u8; 32] = bytes
        .try_into()
        .map_err(|_| invalid("invalid public key length"))?;
    VerifyingKey::from_bytes(&bytes).map_err(|_| invalid("invalid public key"))
}

pub(super) fn key_paths(directory: &Path, name: &str) -> io::Result<KeyPaths> {
    if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid key name",
        ));
    }
    if !directory.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "output directory does not exist",
        ));
    }
    Ok(KeyPaths {
        private: directory.join(format!("{name}.key")),
        public: directory.join(format!("{name}.pub")),
    })
}

pub(super) fn encode_private(encrypted: &[u8]) -> String {
    format!("{PRIVATE_HEADER}\n{}\n", hex::encode(encrypted))
}

pub(super) fn encode_public(public_key: &VerifyingKey) -> String {
    format!("{PUBLIC_HEADER}\n{}\n", hex::encode(public_key.as_bytes()))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
