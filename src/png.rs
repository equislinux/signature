use std::{
    io::{self, Read},
    ops::Range,
};

const SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

const MESSAGE_CHUNK: &[u8; 4] = b"pmSG";
const MAX_MESSAGE_CHUNK_BYTES: u32 = 64 * 1024 + 4096;

pub struct Dimensions {
    pub width: u32,
    pub height: u32,
}

pub struct Inspection {
    pub dimensions: Dimensions,
    pub has_trailing_data: bool,
    message_range: Option<Range<usize>>,
    end_offset: usize,
}

impl Inspection {
    pub fn has_message_block(&self) -> bool {
        self.message_range.is_some()
    }
}

pub fn inspect(mut input: impl Read) -> io::Result<Inspection> {
    let dimensions = read_dimensions(&mut input)?;
    let mut has_image_data = false;
    let mut message_range = None;
    let mut offset = 33_usize;
    let mut buffer = [0_u8; 8192];

    loop {
        let mut chunk = [0_u8; 8];
        input.read_exact(&mut chunk)?;
        let length = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let kind = &chunk[4..8];

        if length > i32::MAX as u32 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid PNG chunk length",
            ));
        }
        if kind == b"IEND" && (length != 0 || !has_image_data) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid PNG end marker",
            ));
        }

        if kind == MESSAGE_CHUNK
            && (message_range.is_some() || length == 0 || length > MAX_MESSAGE_CHUNK_BYTES)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid or duplicate png-message block",
            ));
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

        let next_offset = offset.checked_add(12 + length as usize).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "PNG size exceeds supported range",
            )
        })?;
        if kind == MESSAGE_CHUNK {
            message_range = Some(offset + 8..next_offset - 4);
        }
        if kind == b"IDAT" {
            has_image_data = true;
        }
        if kind == b"IEND" {
            let mut extra = [0_u8; 1];
            return Ok(Inspection {
                dimensions,
                has_trailing_data: input.read(&mut extra)? != 0,
                message_range,
                end_offset: offset,
            });
        }
        offset = next_offset;
    }
}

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
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "PNG CRC mismatch",
        ));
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

    fn insert_test_message_block(image: &mut Vec<u8>) {
        let payload = b"fixture bytes";
        let mut block = (payload.len() as u32).to_be_bytes().to_vec();
        block.extend_from_slice(MESSAGE_CHUNK);
        block.extend_from_slice(payload);
        let crc = crc32fast::hash(&block[4..]);
        block.extend_from_slice(&crc.to_be_bytes());
        let end_marker = image.len() - 12;
        image.splice(end_marker..end_marker, block);
    }

    #[test]
    fn recognizes_its_message_block() {
        let mut image = SAMPLE.to_vec();
        assert!(
            !inspect(&image[..])
                .expect("inspect sample")
                .has_message_block()
        );
        insert_test_message_block(&mut image);
        let report = inspect(&image[..]).expect("inspect sample with message block");
        assert!(report.has_message_block());
        assert!(!report.has_trailing_data);
    }

    #[test]
    fn rejects_duplicate_message_blocks() {
        let mut image = SAMPLE.to_vec();
        insert_test_message_block(&mut image);
        insert_test_message_block(&mut image);
        let Err(error) = inspect(&image[..]) else {
            panic!("expected a duplicate message block error");
        };
        assert_eq!(error.to_string(), "invalid or duplicate png-message block");
    }

    #[test]
    fn recovers_an_encrypted_message_from_a_png_copy() {
        let message = b"Message for the PNG test.";
        let password = || age::secrecy::SecretString::from("test passphrase only".to_owned());
        let encrypted = crate::crypto::encrypt(message, password()).expect("encrypt message");
        let mut copy = embed_message(SAMPLE, &encrypted).expect("embed encrypted message");

        let stored = encrypted_message(&copy)
            .expect("read PNG")
            .expect("find message");
        assert_eq!(stored, encrypted.as_slice());
        let recovered = crate::crypto::decrypt(stored, password()).expect("decrypt message");
        assert_eq!(recovered, message);

        let range = inspect(copy.as_slice())
            .expect("inspect copy")
            .message_range
            .unwrap();
        copy.drain(range.start - 8..range.end + 4);
        assert_eq!(copy.as_slice(), SAMPLE);
    }

    #[test]
    fn refuses_to_embed_a_second_message() {
        let copy = embed_message(SAMPLE, b"first fixture").expect("embed fixture");
        assert!(embed_message(&copy, b"second fixture").is_err());
    }

    #[test]
    fn refuses_to_embed_when_the_png_has_extra_data() {
        let mut image = SAMPLE.to_vec();
        image.extend_from_slice(b"extra");
        assert!(embed_message(&image, b"fixture").is_err());
    }

    #[test]
    fn reports_data_after_iend() {
        let mut input = SAMPLE.to_vec();
        input.extend_from_slice(b"extra");
        assert!(
            inspect(&input[..])
                .expect("inspect sample")
                .has_trailing_data
        );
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
