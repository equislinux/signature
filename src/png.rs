use std::io::{self, Read};

const SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

pub struct Dimensions {
    pub width: u32,
    pub height: u32,
}

pub fn read_dimensions(mut input: impl Read) -> io::Result<Dimensions> {
    // Read only the signature and the first chunk.
    let mut header = [0_u8; 33];
    input.read_exact(&mut header)?;

    if header[..8] != SIGNATURE {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "not a PNG file"));
    }

    if &header[8..16] != b"\x00\x00\x00\x0dIHDR" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing or invalid PNG image header",
        ));
    }

    let width = u32::from_be_bytes([header[16], header[17], header[18], header[19]]);
    let height = u32::from_be_bytes([header[20], header[21], header[22], header[23]]);
    if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid PNG dimensions",
        ));
    }

    Ok(Dimensions { width, height })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_dimensions_from_png_header() {
        let header = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\
                       \x00\x00\x00\x02\x00\x00\x00\x03\x08\x02\x00\x00\x00\
                       \x00\x00\x00\x00";
        let dimensions = read_dimensions(&header[..]).expect("read test PNG header");
        assert_eq!((dimensions.width, dimensions.height), (2, 3));
    }

    #[test]
    fn rejects_other_file_formats() {
        let input = [0_u8; 33];
        assert!(read_dimensions(&input[..]).is_err());
    }

    #[test]
    fn rejects_truncated_headers() {
        assert!(read_dimensions(&SIGNATURE[..]).is_err());
    }
}
