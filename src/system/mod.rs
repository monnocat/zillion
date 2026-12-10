//! Modules for defining and implementing naming systems.

mod simplified;
pub use simplified::Simplified;

use core::fmt;

use crate::{error::Error, types::Group};

/// Trait for defining a naming system.
pub trait System {
    /// Append a group of prefixes to the writer.
    fn append_group<W: fmt::Write>(writer: &mut W, group: Group) -> Result<(), Error>;

    /// Finish writing the number name.
    fn finish<W: fmt::Write>(writer: &mut W) -> Result<(), Error>;
}
