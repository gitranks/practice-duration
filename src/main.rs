//! The command: reads a duration and writes it in every form there is.

use std::process::ExitCode;

use duration_text::{format, format_clock, parse};

fn main() -> ExitCode {
    let text = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    match parse(&text) {
        Ok(duration) => {
            println!("{}", format(duration));
            println!("{}", format_clock(duration));
            println!("{} seconds", duration.as_secs());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("practice-duration: {error}");
            ExitCode::from(2)
        }
    }
}
