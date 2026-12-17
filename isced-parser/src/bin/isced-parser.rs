use isced_parser::{Result};

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let args = std::env::args();
    println!("{:?}", args);
    Ok(())
}