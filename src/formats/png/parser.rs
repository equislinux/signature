use super::{MAX_MESSAGE_CHUNK_BYTES, MESSAGE_CHUNK, SIGNATURE};
use std::io::{self, Read};
use std::ops::Range;

pub struct Dimensions {
    pub width: u32,
    pub height: u32,
}

pub struct Inspection {
    pub dimensions: Dimensions,
    pub has_trailing_data: bool,
    pub(super) message_range: Option<Range<usize>>,
    pub(super) end_offset: usize,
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

pub fn read_dimensions(mut input: impl Read) -> io::Result<Dimensions> {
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
