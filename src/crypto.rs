use age::secrecy::SecretString;
use std::error::Error;
use std::io::{self, Read, Write};

const MAX_MESSAGE_BYTES: usize = 64 * 1024;
const MAX_ENCRYPTED_BYTES: usize = MAX_MESSAGE_BYTES + 4096;

pub fn encrypt(message: &[u8], password: SecretString) -> Result<Vec<u8>, Box<dyn Error>> {
    if message.len() > MAX_MESSAGE_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "message exceeds 64 KiB").into());
    }

    let mut encrypted = Vec::new();
    let mut writer = age::Encryptor::with_user_passphrase(password).wrap_output(&mut encrypted)?;
    writer.write_all(message)?;
    writer.finish()?;
    Ok(encrypted)
}

pub fn decrypt(encrypted: &[u8], password: SecretString) -> Result<Vec<u8>, Box<dyn Error>> {
    if encrypted.len() > MAX_ENCRYPTED_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "encrypted message is too large",
        )
        .into());
    }

    let decryptor = age::Decryptor::new(encrypted)?;
    let identity = age::scrypt::Identity::new(password);
    let reader = decryptor.decrypt(std::iter::once(&identity as &dyn age::Identity))?;

    let mut message = Vec::new();
    reader
        .take((MAX_MESSAGE_BYTES + 1) as u64)
        .read_to_end(&mut message)?;
    if message.len() > MAX_MESSAGE_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "message exceeds 64 KiB").into());
    }
    Ok(message)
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
