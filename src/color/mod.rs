use std::fmt::{Display, Debug, LowerExp, LowerHex, UpperExp, UpperHex, Binary, Octal, Pointer};

mod color;
pub use color::*;

#[cfg(feature = "ansi")]
pub mod ansi;
