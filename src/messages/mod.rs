mod trailer;

use crate::formats::png;
use std::io;

pub fn is_png(data: &[u8]) -> bool {
    png::is_png(data)
}

pub fn embed(data: &[u8], encrypted: &[u8]) -> io::Result<Vec<u8>> {
    if is_png(data) {
        png::embed_message(data, encrypted)
    } else {
        trailer::embed(data, encrypted)
    }
}

pub fn extract(data: &[u8]) -> io::Result<Option<&[u8]>> {
    if is_png(data) {
        png::encrypted_message(data)
    } else {
        trailer::extract(data)
    }
}

#[cfg(test)]
mod tests {
    use super::is_png;

    #[test]
    fn detects_png_signature() {
        assert!(is_png(b"\x89PNG\r\n\x1a\n"));
        assert!(!is_png(b"not a png"));
    }
}
