pub mod embed;
pub mod extract;
pub mod keygen;
pub mod sign;
pub mod verify;

use std::path::{Path, PathBuf};

pub(crate) fn signature_path(file: &Path) -> PathBuf {
    appended(file, ".sig")
}

pub(crate) fn signed_path(file: &Path) -> PathBuf {
    appended(file, ".signed")
}

fn appended(file: &Path, suffix: &str) -> PathBuf {
    let mut path = file.as_os_str().to_os_string();
    path.push(suffix);
    PathBuf::from(path)
}
