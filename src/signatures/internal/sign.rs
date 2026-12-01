use super::block::{InternalSignature, encode};
use super::payload::signing_message;
use crate::io_util;
use ed25519_dalek::{Signer, SigningKey};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

pub fn sign_file(path: &Path, key: &SigningKey) -> io::Result<InternalSignature> {
    let digest = io_util::hash_file(path)?;
    Ok(InternalSignature {
        public_key: key.verifying_key(),
        signature: key.sign(&signing_message(&digest)),
    })
}

pub fn write_signed_file(
    input: &Path,
    output: &Path,
    signature: &InternalSignature,
) -> io::Result<()> {
    let trailer = encode(signature);
    #[cfg(unix)]
    let mode = {
        use std::os::unix::fs::PermissionsExt;
        Some(fs::metadata(input)?.permissions().mode() & 0o7777)
    };
    #[cfg(not(unix))]
    let mode = None;
    io_util::write_new_with(output, mode, |out| {
        let mut source = File::open(input)?;
        io::copy(&mut source, out)?;
        out.write_all(&trailer)?;
        Ok(())
    })
}
