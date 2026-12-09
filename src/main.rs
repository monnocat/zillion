use std::env;

use eyre::Result;

fn main() -> Result {
    let args = env::args();
    let n = args
        .skip(1)
        .next()
        .map_or_else(|| Ok(rand::random_range(1..1000usize)), |s| s.parse())?;

    println!("zillion({n}) = {}", zillion::zillion(n as usize)?);

    Ok(())
}
