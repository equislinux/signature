mod envelope;
mod payload;
mod sign;
mod verify;

pub use envelope::DetachedSignature;
pub use sign::sign_file;
pub use verify::verify_file;

use std::io;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
mod tests;
