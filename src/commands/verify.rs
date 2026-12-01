use super::signature_path;
use crate::keys;
use crate::signatures::detached::{self, DetachedSignature};
use crate::signatures::internal;
use ed25519_dalek::VerifyingKey;
use std::io;
use std::path::Path;

pub fn run(file: &Path, signature_file: Option<&Path>, key_path: Option<&Path>) -> io::Result<()> {
    let expected_key = key_path.map(keys::load_public).transpose()?;

    if let Some(path) = signature_file {
        let signature = DetachedSignature::read_file(path)?;
        detached::verify_file(file, &signature, expected_key.as_ref())?;
        report("detached", &signature.public_key, expected_key.is_none());
        return Ok(());
    }

    if let Some(stored) = internal::read_signature(file)? {
        internal::verify_file(file, &stored, expected_key.as_ref())?;
        report(
            "embedded",
            &stored.signature.public_key,
            expected_key.is_none(),
        );
        return Ok(());
    }

    let sidecar = signature_path(file);
    if !sidecar.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "no embedded signature or sidecar found",
        ));
    }
    let signature = DetachedSignature::read_file(&sidecar)?;
    detached::verify_file(file, &signature, expected_key.as_ref())?;
    report("detached", &signature.public_key, expected_key.is_none());
    Ok(())
}

fn report(mode: &str, public_key: &VerifyingKey, untrusted: bool) {
    println!("Signature valid ({mode}).");
    println!("Key ID:      {}", hex::encode(keys::key_id(public_key)));
    println!("Fingerprint: {}", keys::fingerprint(public_key));
    if untrusted {
        eprintln!(
            "warning: the public key was read from the signature; use --key to pin a trusted key"
        );
    }
}
