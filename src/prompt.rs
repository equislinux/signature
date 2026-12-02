use age::secrecy::{ExposeSecret, SecretString};
use std::io;

pub(crate) fn prompt_passphrase(prompt: &str) -> io::Result<SecretString> {
    let passphrase = SecretString::from(rpassword::prompt_password(prompt)?);
    if passphrase.expose_secret().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "passphrase cannot be empty",
        ));
    }
    Ok(passphrase)
}

pub(crate) fn prompt_new_secret(
    prompt: &str,
    confirmation_prompt: &str,
) -> io::Result<SecretString> {
    let passphrase = prompt_passphrase(prompt)?;
    let confirmation = prompt_passphrase(confirmation_prompt)?;
    if passphrase.expose_secret() != confirmation.expose_secret() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "passphrases do not match",
        ));
    }
    Ok(passphrase)
}
