use std::io;

const MAGIC: &[u8; 4] = b"PMG1";
const VERSION: u8 = 1;
const FOOTER_LEN: usize = 4 + 1 + 8 + 4;
const MAX_CIPHERTEXT_BYTES: usize = 64 * 1024 + 4096;

pub fn embed(data: &[u8], encrypted: &[u8]) -> io::Result<Vec<u8>> {
    if encrypted.is_empty() || encrypted.len() > MAX_CIPHERTEXT_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid encrypted message size",
        ));
    }
    if extract(data)?.is_some() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "file already has an embedded message",
        ));
    }

    let mut output = Vec::with_capacity(data.len() + encrypted.len() + FOOTER_LEN);
    output.extend_from_slice(data);
    output.extend_from_slice(encrypted);
    output.extend_from_slice(MAGIC);
    output.push(VERSION);
    output.extend_from_slice(&(encrypted.len() as u64).to_be_bytes());
    output.extend_from_slice(&crc32fast::hash(encrypted).to_be_bytes());
    Ok(output)
}

pub fn extract(data: &[u8]) -> io::Result<Option<&[u8]>> {
    if data.len() < FOOTER_LEN {
        return Ok(None);
    }

    let footer = &data[data.len() - FOOTER_LEN..];
    if &footer[..4] != MAGIC {
        return Ok(None);
    }
    if footer[4] != VERSION {
        return Err(invalid("unsupported message version"));
    }

    let length = u64::from_be_bytes([
        footer[5], footer[6], footer[7], footer[8], footer[9], footer[10], footer[11], footer[12],
    ]);
    let length: usize = length
        .try_into()
        .map_err(|_| invalid("message length exceeds supported range"))?;
    let stored_crc = u32::from_be_bytes([footer[13], footer[14], footer[15], footer[16]]);

    if length == 0 {
        return Err(invalid("empty message payload"));
    }
    if length > data.len() - FOOTER_LEN {
        return Err(invalid("message length exceeds file size"));
    }

    let start = data.len() - FOOTER_LEN - length;
    let encrypted = &data[start..data.len() - FOOTER_LEN];
    if crc32fast::hash(encrypted) != stored_crc {
        return Err(invalid("message checksum mismatch"));
    }
    Ok(Some(encrypted))
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &[u8] = b"original file bytes";
    const MESSAGE: &[u8] = b"encrypted message fixture";

    #[test]
    fn round_trips_a_message_trailer() {
        let output = embed(DATA, MESSAGE).expect("embed message");
        assert_eq!(&output[..DATA.len()], DATA);
        assert_eq!(extract(&output).expect("extract message"), Some(MESSAGE));
    }

    #[test]
    fn reports_files_without_a_trailer() {
        assert!(extract(DATA).expect("inspect data").is_none());
        assert!(extract(b"").expect("inspect empty data").is_none());
    }

    #[test]
    fn refuses_to_embed_a_second_message() {
        let output = embed(DATA, MESSAGE).expect("embed message");
        assert!(embed(&output, b"second message").is_err());
    }

    #[test]
    fn rejects_a_tampered_payload() {
        let mut output = embed(DATA, MESSAGE).expect("embed message");
        let payload = output.len() - FOOTER_LEN - MESSAGE.len();
        output[payload] ^= 1;
        assert!(extract(&output).is_err());
    }

    #[test]
    fn rejects_an_unsupported_version() {
        let mut output = embed(DATA, MESSAGE).expect("embed message");
        let version = output.len() - FOOTER_LEN + 4;
        output[version] = VERSION + 1;
        assert!(extract(&output).is_err());
    }

    #[test]
    fn rejects_an_oversized_length() {
        let mut output = embed(DATA, MESSAGE).expect("embed message");
        let length_start = output.len() - FOOTER_LEN + 5;
        output[length_start..length_start + 8].fill(0xff);
        assert!(extract(&output).is_err());
    }

    #[test]
    fn rejects_empty_ciphertext() {
        assert!(embed(DATA, b"").is_err());
    }
}
