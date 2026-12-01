use ed25519_dalek::VerifyingKey;

pub fn key_id(key: &VerifyingKey) -> [u8; 8] {
    let digest = blake3::hash(key.as_bytes());
    let mut id = [0_u8; 8];
    id.copy_from_slice(&digest.as_bytes()[..8]);
    id
}

pub fn fingerprint(key: &VerifyingKey) -> String {
    blake3::hash(key.as_bytes()).to_hex().to_string()
}
