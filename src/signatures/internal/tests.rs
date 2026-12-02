use super::block::{BLOCK_LEN, FOOTER_LEN};
use super::{read_signature, sign_file, verify_file, write_signed_file};
use ed25519_dalek::SigningKey;
use std::path::Path;

fn signing_key() -> SigningKey {
    SigningKey::from_bytes(&[7_u8; 32])
}

fn signed_file(dir: &Path, bytes: &[u8]) -> std::path::PathBuf {
    let input = dir.join("input.bin");
    let output = dir.join("output.signed");
    std::fs::write(&input, bytes).expect("write input");
    let signature = sign_file(&input, &signing_key()).expect("sign fixture");
    write_signed_file(&input, &output, &signature).expect("write signed file");
    output
}

#[test]
fn embeds_and_verifies_arbitrary_bytes() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let output = signed_file(dir.path(), b"\x00\xffbinary content\x00");
    let stored = read_signature(&output)
        .expect("read signature")
        .expect("find signature");
    verify_file(&output, &stored, None).expect("verify fixture");
}

#[test]
fn embeds_and_verifies_an_empty_file() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let output = signed_file(dir.path(), b"");
    let stored = read_signature(&output)
        .expect("read signature")
        .expect("find signature");
    verify_file(&output, &stored, None).expect("verify empty fixture");
}

#[test]
fn rejects_modified_content() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let output = signed_file(dir.path(), b"original content");
    let stored = read_signature(&output)
        .expect("read signature")
        .expect("find signature");
    let mut data = std::fs::read(&output).expect("read signed file");
    data[0] ^= 1;
    std::fs::write(&output, data).expect("overwrite fixture");
    assert!(verify_file(&output, &stored, None).is_err());
}

#[test]
fn rejects_a_different_public_key() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let output = signed_file(dir.path(), b"original content");
    let stored = read_signature(&output)
        .expect("read signature")
        .expect("find signature");
    let other = SigningKey::from_bytes(&[9_u8; 32]).verifying_key();
    assert!(verify_file(&output, &stored, Some(&other)).is_err());
}

#[test]
fn reports_files_without_a_signature() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let input = dir.path().join("plain.bin");
    std::fs::write(&input, b"plain content").expect("write input");
    assert!(read_signature(&input).expect("read plain file").is_none());
}

#[test]
fn rejects_a_corrupted_signature_block() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let output = signed_file(dir.path(), b"content");
    let mut data = std::fs::read(&output).expect("read signed file");
    let block_start = data.len() - FOOTER_LEN - BLOCK_LEN;
    data[block_start + 20] ^= 1;
    std::fs::write(&output, data).expect("write corrupted file");
    assert!(read_signature(&output).is_err());
}

#[test]
fn refuses_to_overwrite_an_existing_output() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let input = dir.path().join("input.bin");
    let output = dir.path().join("output.signed");
    std::fs::write(&input, b"content").expect("write input");
    let signature = sign_file(&input, &signing_key()).expect("sign fixture");
    write_signed_file(&input, &output, &signature).expect("write signed file");
    assert!(write_signed_file(&input, &output, &signature).is_err());
}
