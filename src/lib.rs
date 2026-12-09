#![cfg_attr(not(feature = "std"), no_std)]

use thiserror::Error;

#[derive(Debug, Error)]
#[error("value out of range")]
pub struct OutOfRangeError;

const EXCEPTIONS: &[&str] = &[
    "", "mi", "bi", "tri", "quadri", "quinti", "sexti", "septi", "octi", "noni",
];

const UNITS: &[&str] = &[
    "", "un", "duo", "tre", "quattuor", "quin", "sex", "septen", "octo", "nove",
];

const TENS: &[&str] = &[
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

const HUNDREDS: &[&str] = &[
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

#[cfg(feature = "std")]
pub fn zillion(n: usize) -> Result<String, OutOfRangeError> {
    let mut s = parts(n)?.join("");

    s.pop();
    s.push_str("illion");

    Ok(s)
}

pub fn parts(n: usize) -> Result<[&'static str; 3], OutOfRangeError> {
    if !(1..1000).contains(&n) {
        return Err(OutOfRangeError);
    }

    if n < 10 {
        return Ok([EXCEPTIONS[n], "", ""]);
    }

    Ok([UNITS[n % 10], TENS[(n / 10) % 10], HUNDREDS[(n / 100) % 10]])
}
