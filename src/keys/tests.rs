use super::{generate_keypair, load_private, load_public};
use age::secrecy::SecretString;
use std::io;

fn passphrase(value: &str) -> SecretString {
    SecretString::from(value.to_owned())
}

#[test]
fn generates_and_loads_a_keypair() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let (paths, public) = generate_keypair(directory.path(), "test", passphrase("correct horse"))
        .expect("generate keypair");

    let loaded_public = load_public(&paths.public).expect("load public key");
    assert_eq!(loaded_public.as_bytes(), public.as_bytes());

    let signing = load_private(&paths.private)
        .expect("load private key")
        .decrypt(passphrase("correct horse"))
        .expect("decrypt private key");
    assert_eq!(signing.verifying_key().as_bytes(), public.as_bytes());
}

#[test]
fn rejects_the_wrong_passphrase() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let (paths, _) = generate_keypair(directory.path(), "test", passphrase("correct horse"))
        .expect("generate keypair");
    let encrypted = load_private(&paths.private).expect("load private key");
    assert!(encrypted.decrypt(passphrase("wrong passphrase")).is_err());
}

#[test]
fn refuses_to_overwrite_existing_keys() {
    let directory = tempfile::tempdir().expect("temporary directory");
    generate_keypair(directory.path(), "test", passphrase("correct horse"))
        .expect("generate keypair");
    let error = generate_keypair(directory.path(), "test", passphrase("correct horse"))
        .expect_err("second keypair should fail");
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
}
