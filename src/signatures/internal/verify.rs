use super::block::{BLOCK_LEN, FOOTER_LEN, FOOTER_MAGIC, InternalSignature, VERSION, decode};
use super::invalid;
use super::payload::signing_message;
use ed25519_dalek::VerifyingKey;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

pub struct StoredSignature {
    pub signature: InternalSignature,
    payload_len: u64,
}

pub fn read_signature(path: &Path) -> io::Result<Option<StoredSignature>> {
    let mut file = File::open(path)?;
    let length = file.metadata()?.len();
    let trailer_len = (BLOCK_LEN + FOOTER_LEN) as u64;
    if length < trailer_len {
        return Ok(None);
    }

    file.seek(SeekFrom::End(-(FOOTER_LEN as i64)))?;
    let mut footer = [0_u8; FOOTER_LEN];
    file.read_exact(&mut footer)?;
    if &footer[..4] != FOOTER_MAGIC {
        return Ok(None);
    }
    if footer[4] != VERSION {
        return Err(invalid("unsupported internal signature version"));
    }

    let block_len = u32::from_be_bytes([footer[5], footer[6], footer[7], footer[8]]) as usize;
    let stored_crc = u32::from_be_bytes([footer[9], footer[10], footer[11], footer[12]]);
    if block_len != BLOCK_LEN {
        return Err(invalid("invalid internal signature block length"));
    }

    let payload_len = length - trailer_len;
    file.seek(SeekFrom::Start(payload_len))?;
    let mut block = [0_u8; BLOCK_LEN];
    file.read_exact(&mut block)?;
    if crc32fast::hash(&block) != stored_crc {
        return Err(invalid("internal signature checksum mismatch"));
    }

    Ok(Some(StoredSignature {
        signature: decode(&block)?,
        payload_len,
    }))
}

pub fn verify_file(
    path: &Path,
    stored: &StoredSignature,
    expected_key: Option<&VerifyingKey>,
) -> io::Result<()> {
    if expected_key.is_some_and(|key| key.as_bytes() != stored.signature.public_key.as_bytes()) {
        return Err(invalid(
            "signature was not created by the supplied public key",
        ));
    }

    let digest = hash_prefix(path, stored.payload_len)?;
    stored
        .signature
        .public_key
        .verify_strict(&signing_message(&digest), &stored.signature.signature)
        .map_err(|_| invalid("signature verification failed"))
}

fn hash_prefix(path: &Path, limit: u64) -> io::Result<blake3::Hash> {
    let file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    io::copy(&mut file.take(limit), &mut hasher)?;
    Ok(hasher.finalize())
}
