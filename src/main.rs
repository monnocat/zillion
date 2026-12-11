use std::env;

use eyre::Result;

fn main() -> Result {
    let args: Vec<String> = env::args().collect();
    let n: Option<u128> = args.get(1).map(|s| s.parse()).transpose()?;

    if let Some(n) = n {
        println!("zillion({n}) = {}", zillion::zillion(n)?);
    } else {
        let n_digits: u32 = rand::random_range(1..=39);
        let n: u128 = rand::random_range(1..u128::MAX) % 10u128.pow(n_digits);
        println!("zillion({n}) = {}", zillion::zillion(n)?);
    }

    Ok(())
}
