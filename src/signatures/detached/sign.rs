use super::envelope::DetachedSignature;
use super::payload::signing_message;
use crate::io_util;
use ed25519_dalek::{Signer, SigningKey};
use std::io;
use std::path::Path;

pub fn sign_file(path: &Path, key: &SigningKey) -> io::Result<DetachedSignature> {
    let digest = io_util::hash_file(path)?;
    Ok(DetachedSignature {
        public_key: key.verifying_key(),
        signature: key.sign(&signing_message(&digest)),
    })
}
