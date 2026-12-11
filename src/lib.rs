#![warn(missing_docs, clippy::all, clippy::allow_attributes_without_reason)]
#![doc = include_str!("../README-DOC.md")]

mod error;
mod functions;
pub mod system;
pub mod types;

pub use error::{Error, OutOfRangeError};
pub use functions::{zillion, zillion_with};
pub use types::{Digit, Group, Place};
