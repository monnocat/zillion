use std::fmt;

use crate::{
    error::Error,
    system::{Simplified, System},
    types::{Digit, Group},
};

/// Generate the name for the nth zillion number using the simplified system.
pub fn zillion(n: usize) -> Result<String, Error> {
    let mut s: String = String::new();
    zillion_with::<String, Simplified>(&mut s, n)?;
    Ok(s)
}

/// Write the name for the nth zillion number using a particular naming system to the given writer.
pub fn zillion_with<W: fmt::Write, S: System>(writer: &mut W, n: usize) -> Result<(), Error> {
    if n == 0 {
        return Err(Error::OutOfRangeError);
    }

    let n_groups: usize = (((n as f32).log10().floor() + 1.0) / 3.0).ceil() as usize;

    let mut index: usize = 0;

    while index < n_groups {
        let group: usize = n / (1000usize.pow((n_groups - index - 1) as u32));
        let units: Digit = Digit::try_from((group % 10) as u8)?;
        let tens: Digit = Digit::try_from(((group / 10) % 10) as u8)?;
        let hundreds: Digit = Digit::try_from(((group / 100) % 10) as u8)?;

        S::append_group(
            writer,
            Group {
                index,
                units,
                tens,
                hundreds,
            },
        )?;

        index += 1;
    }

    S::finish(writer)?;

    Ok(())
}
