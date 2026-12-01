use super::invalid;
use crate::keys::key_id;
use ed25519_dalek::{Signature, VerifyingKey};
use std::io;

const BLOCK_MAGIC: &[u8; 4] = b"SGB1";
pub(super) const FOOTER_MAGIC: &[u8; 4] = b"SGF1";
pub(super) const VERSION: u8 = 1;
const ALGORITHM: u8 = 1;
const HASH: u8 = 1;
pub(super) const BLOCK_LEN: usize = 111;
pub(super) const FOOTER_LEN: usize = 13;

pub struct InternalSignature {
    pub public_key: VerifyingKey,
    pub signature: Signature,
}

pub(super) fn encode(signature: &InternalSignature) -> Vec<u8> {
    let mut block = [0_u8; BLOCK_LEN];
    block[0..4].copy_from_slice(BLOCK_MAGIC);
    block[4] = VERSION;
    block[5] = ALGORITHM;
    block[6] = HASH;
    block[7..15].copy_from_slice(&key_id(&signature.public_key));
    block[15..47].copy_from_slice(signature.public_key.as_bytes());
    block[47..111].copy_from_slice(&signature.signature.to_bytes());

    let mut output = Vec::with_capacity(BLOCK_LEN + FOOTER_LEN);
    output.extend_from_slice(&block);
    output.extend_from_slice(FOOTER_MAGIC);
    output.push(VERSION);
    output.extend_from_slice(&(BLOCK_LEN as u32).to_be_bytes());
    output.extend_from_slice(&crc32fast::hash(&block).to_be_bytes());
    output
}

pub(super) fn decode(block: &[u8]) -> io::Result<InternalSignature> {
    if block.len() != BLOCK_LEN {
        return Err(invalid("invalid internal signature length"));
    }
    if &block[0..4] != BLOCK_MAGIC {
        return Err(invalid("invalid internal signature block"));
    }
    if block[4] != VERSION {
        return Err(invalid("unsupported internal signature version"));
    }
    if block[5] != ALGORITHM {
        return Err(invalid("unsupported internal signature algorithm"));
    }
    if block[6] != HASH {
        return Err(invalid("unsupported internal signature hash"));
    }

    let stored_key_id: [u8; 8] = block[7..15]
        .try_into()
        .map_err(|_| invalid("invalid key id"))?;
    let public_key_bytes: [u8; 32] = block[15..47]
        .try_into()
        .map_err(|_| invalid("invalid public key encoding"))?;
    let signature_bytes: [u8; 64] = block[47..111]
        .try_into()
        .map_err(|_| invalid("invalid signature encoding"))?;

    let public_key =
        VerifyingKey::from_bytes(&public_key_bytes).map_err(|_| invalid("invalid public key"))?;
    if key_id(&public_key) != stored_key_id {
        return Err(invalid("key id does not match the public key"));
    }

    Ok(InternalSignature {
        public_key,
        signature: Signature::from_bytes(&signature_bytes),
    })
}
