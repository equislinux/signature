use blake3::Hash;

const DOMAIN: &[u8] = b"signature/v1/internal\0";

pub(super) fn signing_message(digest: &Hash) -> Vec<u8> {
    let mut message = Vec::with_capacity(DOMAIN.len() + digest.as_bytes().len());
    message.extend_from_slice(DOMAIN);
    message.extend_from_slice(digest.as_bytes());
    message
}
