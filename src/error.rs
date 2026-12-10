use std::fmt;

use thiserror::Error;

/// The error returned when a value was out of range.
#[derive(Debug, Error)]
#[error("value out of range")]
pub struct OutOfRangeError;

/// The possible errors that generating a number name can encounter.
#[derive(Debug, Error)]
pub enum Error {
    /// The value was out of range. This only happens when n is 0.
    #[error("value out of range")]
    OutOfRangeError,

    /// See [fmt::Error].
    #[error(transparent)]
    Fmt(fmt::Error),

    /// The group at index=0 was all zeroes.
    #[error("empty first group")]
    EmptyFirstGroup,
}

impl From<OutOfRangeError> for Error {
    fn from(_: OutOfRangeError) -> Self {
        Error::OutOfRangeError
    }
}

impl From<fmt::Error> for Error {
    fn from(value: fmt::Error) -> Self {
        Error::Fmt(value)
    }
}
