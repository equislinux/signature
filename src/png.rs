use std::io::{self, Read};

const SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

pub struct Dimensions {
    pub width: u32,
    pub height: u32,
}

pub struct Inspection {
    pub dimensions: Dimensions,
    pub has_trailing_data: bool,
}

pub fn inspect(mut input: impl Read) -> io::Result<Inspection> {
    let dimensions = read_dimensions(&mut input)?;
    let mut has_image_data = false;
    let mut buffer = [0_u8; 8192];

    loop {
        let mut chunk = [0_u8; 8];
        input.read_exact(&mut chunk)?;
        let length = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let kind = &chunk[4..8];

        if length > i32::MAX as u32 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid PNG chunk length"));
        }
        if kind == b"IEND" && (length != 0 || !has_image_data) {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid PNG end marker"));
        }

        // Check each chunk without loading all of its data into memory.
        let mut crc = crc32fast::Hasher::new();
        crc.update(kind);
        let mut remaining = length as usize;
        while remaining > 0 {
            let size = remaining.min(buffer.len());
            input.read_exact(&mut buffer[..size])?;
            crc.update(&buffer[..size]);
            remaining -= size;
        }
        let mut stored_crc = [0_u8; 4];
        input.read_exact(&mut stored_crc)?;
        verify_crc(crc.finalize(), stored_crc)?;

        if kind == b"IDAT" {
            has_image_data = true;
        }
        if kind == b"IEND" {
            let mut extra = [0_u8; 1];
            return Ok(Inspection {
                dimensions,
                has_trailing_data: input.read(&mut extra)? != 0,
            });
        }
    }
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

    let stored_crc = [header[29], header[30], header[31], header[32]];
    verify_crc(crc32fast::hash(&header[12..29]), stored_crc)?;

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

fn verify_crc(calculated: u32, stored: [u8; 4]) -> io::Result<()> {
    if calculated != u32::from_be_bytes(stored) {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "PNG CRC mismatch"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Complete 2 by 3 RGB PNG with CRCs generated independently using zlib.
    const SAMPLE: &[u8] = b"\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\
        \x00\x00\x00\x02\x00\x00\x00\x03\x08\x02\x00\x00\x00\x36\x88\x49\
        \xd6\x00\x00\x00\x10\x49\x44\x41\x54\x78\x9c\x63\x70\x68\x38\x00\
        \x44\x0c\x28\x14\x00\x5b\x95\x09\x01\xee\x3e\xaf\xa8\x00\x00\x00\
        \x00\x49\x45\x4e\x44\xae\x42\x60\x82";

    #[test]
    fn reads_dimensions_from_png_header() {
        let dimensions = read_dimensions(SAMPLE).expect("read test PNG header");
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

    #[test]
    fn recognizes_a_png_ending_at_iend() {
        assert!(!inspect(SAMPLE).expect("inspect sample").has_trailing_data);
    }

    #[test]
    fn reports_data_after_iend() {
        let mut input = SAMPLE.to_vec();
        input.extend_from_slice(b"extra");
        assert!(inspect(&input[..]).expect("inspect sample").has_trailing_data);
    }

    #[test]
    fn rejects_truncated_chunks() {
        let Err(error) = inspect(&SAMPLE[..SAMPLE.len() - 1]) else {
            panic!("expected a truncated chunk error");
        };
        assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn rejects_a_corrupted_ihdr() {
        let mut input = SAMPLE.to_vec();
        input[19] ^= 1;
        let Err(error) = inspect(&input[..]) else {
            panic!("expected an IHDR CRC error");
        };
        assert_eq!(error.to_string(), "PNG CRC mismatch");
    }

    #[test]
    fn rejects_a_corrupted_idat() {
        let mut input = SAMPLE.to_vec();
        // The first IDAT byte follows the 33-byte header and 8-byte chunk prefix.
        input[41] ^= 1;
        let Err(error) = inspect(&input[..]) else {
            panic!("expected an IDAT CRC error");
        };
        assert_eq!(error.to_string(), "PNG CRC mismatch");
    }
}
