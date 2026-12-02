pub mod detached;
pub mod embedded;
pub mod internal;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Detached,
    Internal,
    Embedded,
}
