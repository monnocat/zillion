use core::fmt;

use crate::{
    error::Error,
    system::System,
    types::{Digit, Group},
};

/// The simplified Conway-Wechsler system.
///
/// For more info, refer to the [crate] documentation.
pub struct Simplified;

impl System for Simplified {
    fn append_group<W: fmt::Write>(writer: &mut W, group: Group) -> Result<(), Error> {
        let Group {
            index,
            units,
            tens,
            hundreds,
        } = group;

        match (index, units, tens, hundreds) {
            (0, Digit::Zero, Digit::Zero, Digit::Zero) => return Err(Error::EmptyFirstGroup),
            (_, Digit::Zero, Digit::Zero, Digit::Zero) => {
                writer.write_str("ni")?;
            }
            (_, units, Digit::Zero, Digit::Zero) => {
                writer.write_str(LAST_UNITS[units as usize])?;
            }
            (_, units, tens, Digit::Zero) => {
                writer.write_str(UNITS[units as usize])?;
                writer.write_str(LAST_TENS[tens as usize])?;
            }
            (_, units, tens, hundreds) => {
                writer.write_str(UNITS[units as usize])?;
                writer.write_str(TENS[tens as usize])?;
                writer.write_str(HUNDREDS[hundreds as usize])?;
            }
        }

        writer.write_str("lli")?;

        Ok(())
    }

    fn finish<W: fmt::Write>(writer: &mut W) -> Result<(), Error> {
        writer.write_str("on")?;
        Ok(())
    }
}

const LAST_UNITS: [&str; 10] = [
    "", "mi", "bi", "tri", "quadri", "quinti", "sexti", "septi", "octi", "noni",
];

const UNITS: [&str; 10] = [
    "", "un", "duo", "tre", "quattuor", "quin", "sex", "septen", "octo", "nove",
];

const LAST_TENS: [&str; 10] = [
    "",
    "deci",
    "viginti",
    "triginti",
    "quadraginti",
    "quinquaginti",
    "sexaginti",
    "septuaginti",
    "octoginti",
    "nonaginti",
];

const TENS: [&str; 10] = [
    "",
    "deci",
    "viginti",
    "triginta",
    "quadraginta",
    "quinquaginta",
    "sexaginta",
    "septuaginta",
    "octoginta",
    "nonaginta",
];

const HUNDREDS: [&str; 10] = [
    "",
    "centi",
    "ducenti",
    "tregenti",
    "quadringenti",
    "quingenti",
    "sescenti",
    "septingenti",
    "octingenti",
    "nongenti",
];
