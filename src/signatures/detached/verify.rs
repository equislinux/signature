use super::envelope::DetachedSignature;
use super::invalid;
use super::payload::signing_message;
use crate::io_util;
use ed25519_dalek::VerifyingKey;
use std::io;
use std::path::Path;

pub fn verify_file(
    path: &Path,
    signature: &DetachedSignature,
    expected_key: Option<&VerifyingKey>,
) -> io::Result<()> {
    if expected_key.is_some_and(|key| key.as_bytes() != signature.public_key.as_bytes()) {
        return Err(invalid(
            "signature was not created by the supplied public key",
        ));
    }

    let digest = io_util::hash_file(path)?;
    signature
        .public_key
        .verify_strict(&signing_message(&digest), &signature.signature)
        .map_err(|_| invalid("signature verification failed"))
}
