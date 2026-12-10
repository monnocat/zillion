//! Common types for the library.

use crate::error::OutOfRangeError;

/// A single digit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[allow(missing_docs, reason = "trivial")]
pub enum Digit {
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
}

impl TryFrom<u8> for Digit {
    type Error = OutOfRangeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0 => Digit::Zero,
            1 => Digit::One,
            2 => Digit::Two,
            3 => Digit::Three,
            4 => Digit::Four,
            5 => Digit::Five,
            6 => Digit::Six,
            7 => Digit::Seven,
            8 => Digit::Eight,
            9 => Digit::Nine,
            _ => return Err(OutOfRangeError),
        })
    }
}

/// The place of a digit within a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The units place, i.e. `__X`
    Units,

    /// The tens place, i.e. `_X_`
    Tens,

    /// The hundreds place, i.e. `X__`
    Hundreds,
}

/// The information comprising a number group.
pub struct Group {
    /// The index of the group. The leftmost group is index 0, the next one is 1, and so on.
    pub index: usize,

    /// The digit in the units place.
    pub units: Digit,

    /// The digit in the tens place.
    pub tens: Digit,

    /// The digit in the hundreds place.
    pub hundreds: Digit,
}
