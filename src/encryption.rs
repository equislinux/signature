use age::secrecy::SecretString;
use std::io::{self, Read, Write};

const MAX_PLAINTEXT_BYTES: usize = 64 * 1024;
const MAX_CIPHERTEXT_BYTES: usize = MAX_PLAINTEXT_BYTES + 4096;

pub fn encrypt(plaintext: &[u8], passphrase: SecretString) -> io::Result<Vec<u8>> {
    if plaintext.len() > MAX_PLAINTEXT_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "plaintext exceeds 64 KiB",
        ));
    }

    let mut encrypted = Vec::new();
    let mut writer = age::Encryptor::with_user_passphrase(passphrase)
        .wrap_output(&mut encrypted)
        .map_err(io::Error::other)?;
    writer.write_all(plaintext)?;
    writer.finish().map_err(io::Error::other)?;
    Ok(encrypted)
}

pub fn decrypt(encrypted: &[u8], passphrase: SecretString) -> io::Result<Vec<u8>> {
    if encrypted.len() > MAX_CIPHERTEXT_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "encrypted data is too large",
        ));
    }

    let decryptor = age::Decryptor::new(encrypted).map_err(io::Error::other)?;
    let identity = age::scrypt::Identity::new(passphrase);
    let reader = decryptor
        .decrypt(std::iter::once(&identity as &dyn age::Identity))
        .map_err(io::Error::other)?;

    let mut plaintext = Vec::new();
    reader
        .take((MAX_PLAINTEXT_BYTES + 1) as u64)
        .read_to_end(&mut plaintext)?;
    if plaintext.len() > MAX_PLAINTEXT_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "plaintext exceeds 64 KiB",
        ));
    }
    Ok(plaintext)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MESSAGE: &[u8] = b"An example message for testing.";
    const PASSWORD: &str = "test phrase for this fixture only";

    fn password(value: &str) -> SecretString {
        SecretString::from(value.to_owned())
    }

    #[test]
    fn opens_with_the_correct_password() {
        let encrypted = encrypt(MESSAGE, password(PASSWORD)).expect("encrypt sample");
        let decrypted = decrypt(&encrypted, password(PASSWORD)).expect("decrypt sample");
        assert_eq!(decrypted, MESSAGE);
    }

    #[test]
    fn rejects_an_incorrect_password() {
        let encrypted = encrypt(MESSAGE, password(PASSWORD)).expect("encrypt sample");
        assert!(decrypt(&encrypted, password("incorrect test phrase")).is_err());
    }

    #[test]
    fn rejects_modified_encrypted_data() {
        let mut encrypted = encrypt(MESSAGE, password(PASSWORD)).expect("encrypt sample");
        *encrypted.last_mut().expect("encrypted data is not empty") ^= 1;
        assert!(decrypt(&encrypted, password(PASSWORD)).is_err());
    }
}
