use super::parser::inspect;
use super::{MAX_MESSAGE_CHUNK_BYTES, MESSAGE_CHUNK};
use std::io;

pub fn embed_message(image: &[u8], encrypted: &[u8]) -> io::Result<Vec<u8>> {
    if encrypted.is_empty() || encrypted.len() > MAX_MESSAGE_CHUNK_BYTES as usize {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid encrypted message size",
        ));
    }
    let report = inspect(image)?;
    if report.has_message_block() || report.has_trailing_data {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "input PNG already has a message block or extra data",
        ));
    }

    let mut output = image[..report.end_offset].to_vec();
    let chunk_offset = output.len();
    output.extend_from_slice(&(encrypted.len() as u32).to_be_bytes());
    output.extend_from_slice(MESSAGE_CHUNK);
    output.extend_from_slice(encrypted);
    let crc = crc32fast::hash(&output[chunk_offset + 4..]);
    output.extend_from_slice(&crc.to_be_bytes());
    output.extend_from_slice(&image[report.end_offset..]);
    Ok(output)
}

pub fn encrypted_message(image: &[u8]) -> io::Result<Option<&[u8]>> {
    let report = inspect(image)?;
    Ok(report.message_range.map(|range| &image[range]))
}
