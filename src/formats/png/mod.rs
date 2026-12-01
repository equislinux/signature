pub(crate) mod commands;
mod message;
mod parser;

pub use message::{embed_message, encrypted_message};
pub use parser::{Dimensions, Inspection, inspect, read_dimensions};

const SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";
const MESSAGE_CHUNK: &[u8; 4] = b"pmSG";
const MAX_MESSAGE_CHUNK_BYTES: u32 = 64 * 1024 + 4096;

pub fn is_png(data: &[u8]) -> bool {
    data.starts_with(&SIGNATURE)
}

#[cfg(test)]
mod tests;
