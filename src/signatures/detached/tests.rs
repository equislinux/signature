use super::{DetachedSignature, sign_file, verify_file};
use crate::keys::key_id;
use ed25519_dalek::SigningKey;
use std::io::Write;

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[7_u8; 32])
}

fn sign_bytes(bytes: &[u8]) -> (tempfile::NamedTempFile, DetachedSignature) {
    let mut file = tempfile::NamedTempFile::new().expect("temporary file");
    file.write_all(bytes).expect("write fixture");
    file.flush().expect("flush fixture");
    let signature = sign_file(file.path(), &signing_key()).expect("sign fixture");
    (file, signature)
}

#[test]
fn signs_and_verifies_arbitrary_bytes() {
    let bytes = b"\x00\xffBinary content\nwith newlines\x00";
    let (file, signature) = sign_bytes(bytes);
    verify_file(file.path(), &signature, None).expect("verify fixture");
}

#[test]
fn signs_and_verifies_an_empty_file() {
    let (file, signature) = sign_bytes(b"");
    verify_file(file.path(), &signature, None).expect("verify empty fixture");
}

#[test]
fn rejects_modified_content() {
    let (file, signature) = sign_bytes(b"original content");
    std::fs::write(file.path(), b"modified content").expect("overwrite fixture");
    assert!(verify_file(file.path(), &signature, None).is_err());
}

#[test]
fn rejects_a_different_public_key() {
    let (file, signature) = sign_bytes(b"original content");
    let other = SigningKey::from_bytes(&[9_u8; 32]).verifying_key();
    assert!(verify_file(file.path(), &signature, Some(&other)).is_err());
}

#[test]
fn signature_text_round_trips() {
    let (_, signature) = sign_bytes(b"content");
    let parsed = DetachedSignature::parse(&signature.to_text()).expect("parse signature");
    assert_eq!(
        parsed.public_key.as_bytes(),
        signature.public_key.as_bytes()
    );
    assert_eq!(parsed.signature.to_bytes(), signature.signature.to_bytes());
}

#[test]
fn rejects_a_mismatched_key_id() {
    let (_, signature) = sign_bytes(b"content");
    let text = signature.to_text().replace(
        &format!("key-id {}", hex::encode(key_id(&signature.public_key))),
        "key-id ffffffffffffffff",
    );
    assert!(DetachedSignature::parse(&text).is_err());
}

#[test]
fn rejects_unknown_fields() {
    let (_, signature) = sign_bytes(b"content");
    let text = format!("{}comment hello\n", signature.to_text());
    assert!(DetachedSignature::parse(&text).is_err());
}
