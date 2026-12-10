use std::env;

use eyre::Result;

fn main() -> Result {
    let args: Vec<String> = env::args().collect();
    let n: Option<usize> = args.get(1).map(|s| s.parse()).transpose()?;

    if let Some(n) = n {
        println!("zillion({n}) = {}", zillion::zillion(n as usize)?);
    } else {
        let n_digits: u32 = rand::random_range(1..=20);
        let n: usize = (rand::random::<u64>() as usize) % 10usize.pow(n_digits);
        println!("zillion({n}) = {}", zillion::zillion(n)?);
    }

    Ok(())
}
