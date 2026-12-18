use isced_parser::{Result, open_pdf};
use std::path::Path;

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        return Ok(())
    };
    let Some(pdf_file) = args.next() else {
        print_usage();
        return Ok(())
    };
    exec_command(command, Path::new(&pdf_file))?;
    Ok(())
}

fn parse(path: &Path) -> Result<()> {
    let standard = open_pdf(path)?;
    println!("Parsed Catalog is {:?}", standard);
    Ok(())
}

fn exec_command(cmd: String, path: &Path) -> Result<()> {
    match cmd.as_str() {
        "parse" => parse(path)?,
        _  => print_usage(),
    };
    Ok(())
}

fn print_usage() {
    eprintln!("\nisced_parser command usage:\n
        isced_parser parse <file.pdf>
    ");
}