use crate::keys;
use crate::prompt::prompt_new_secret;
use std::io;
use std::path::Path;

pub fn run(directory: &Path, name: &str) -> io::Result<()> {
    let passphrase = prompt_new_secret("Key passphrase: ", "Confirm key passphrase: ")?;
    let (paths, public_key) = keys::generate_keypair(directory, name, passphrase)?;

    println!("Private key: {}", paths.private.display());
    println!("Public key:  {}", paths.public.display());
    println!("Key ID:      {}", hex::encode(keys::key_id(&public_key)));
    println!("Fingerprint: {}", keys::fingerprint(&public_key));
    Ok(())
}
