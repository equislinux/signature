mod block;
mod payload;
mod sign;
mod verify;

pub use block::InternalSignature;
pub use sign::{sign_file, write_signed_file};
pub use verify::{read_signature, verify_file};

use std::io;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests;
