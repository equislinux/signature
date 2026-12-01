use std::io;

pub fn not_implemented() -> io::Error {
    io::Error::new(
        io::ErrorKind::Unsupported,
        "embedded signatures are not implemented yet",
    )
}
