use super::{MESSAGE_CHUNK, SIGNATURE, embed_message, encrypted_message, inspect, read_dimensions};
use std::io;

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
    let encrypted = crate::encryption::encrypt(message, password()).expect("encrypt message");
    let mut copy = embed_message(SAMPLE, &encrypted).expect("embed encrypted message");

    let stored = encrypted_message(&copy)
        .expect("read PNG")
        .expect("find message");
    assert_eq!(stored, encrypted.as_slice());
    let recovered = crate::encryption::decrypt(stored, password()).expect("decrypt message");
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
    input[41] ^= 1;
    let Err(error) = inspect(&input[..]) else {
        panic!("expected an IDAT CRC error");
    };
    assert_eq!(error.to_string(), "PNG CRC mismatch");
}
