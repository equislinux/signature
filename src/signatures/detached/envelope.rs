use super::invalid;
use crate::io_util;
use crate::keys::key_id;
use ed25519_dalek::{Signature, VerifyingKey};
use std::io;
use std::path::Path;

const HEADER: &str = "signature-v1";
const ALGORITHM: &str = "ed25519";
const HASH: &str = "blake3";
const MAX_SIGNATURE_FILE_BYTES: usize = 4096;

pub struct DetachedSignature {
    pub public_key: VerifyingKey,
    pub signature: Signature,
}

impl DetachedSignature {
    pub fn to_text(&self) -> String {
        format!(
            "{HEADER}\nalgorithm {ALGORITHM}\nhash {HASH}\nkey-id {}\npublic-key {}\nsignature {}\n",
            hex::encode(key_id(&self.public_key)),
            hex::encode(self.public_key.as_bytes()),
            hex::encode(self.signature.to_bytes()),
        )
    }

    pub fn parse(text: &str) -> io::Result<Self> {
        let mut lines = text.lines();
        if lines.next().map(str::trim) != Some(HEADER) {
            return Err(invalid("unrecognized signature file"));
        }

        let mut algorithm = None;
        let mut hash = None;
        let mut key_id_field = None;
        let mut public_key_field = None;
        let mut signature_field = None;

        for line in lines {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (name, value) = line
                .split_once(' ')
                .ok_or_else(|| invalid("malformed signature line"))?;
            let slot: &mut Option<String> = match name {
                "algorithm" => &mut algorithm,
                "hash" => &mut hash,
                "key-id" => &mut key_id_field,
                "public-key" => &mut public_key_field,
                "signature" => &mut signature_field,
                _ => return Err(invalid("unknown signature field")),
            };
            if slot.replace(value.to_owned()).is_some() {
                return Err(invalid("duplicate signature field"));
            }
        }

        if algorithm.as_deref() != Some(ALGORITHM) {
            return Err(invalid("unsupported signature algorithm"));
        }
        if hash.as_deref() != Some(HASH) {
            return Err(invalid("unsupported signature hash"));
        }

        let stored_key_id = decode::<8>(
            key_id_field
                .as_deref()
                .ok_or_else(|| invalid("signature is missing the key id"))?,
            "invalid key id",
        )?;
        let public_key_bytes = decode::<32>(
            public_key_field
                .as_deref()
                .ok_or_else(|| invalid("signature is missing the public key"))?,
            "invalid public key encoding",
        )?;
        let signature_bytes = decode::<64>(
            signature_field
                .as_deref()
                .ok_or_else(|| invalid("signature is missing the signature"))?,
            "invalid signature encoding",
        )?;

        let public_key = VerifyingKey::from_bytes(&public_key_bytes)
            .map_err(|_| invalid("invalid public key"))?;
        if key_id(&public_key) != stored_key_id {
            return Err(invalid("key id does not match the public key"));
        }

        Ok(Self {
            public_key,
            signature: Signature::from_bytes(&signature_bytes),
        })
    }

    pub fn read_file(path: &Path) -> io::Result<Self> {
        let text = io_util::read_text_limited(path, MAX_SIGNATURE_FILE_BYTES)?;
        Self::parse(&text)
    }
}

fn decode<const N: usize>(value: &str, message: &str) -> io::Result<[u8; N]> {
    let bytes = hex::decode(value).map_err(|_| invalid(message))?;
    bytes.try_into().map_err(|_| invalid(message))
}
