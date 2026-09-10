mod semver;

use std::cmp::Ordering;
use std::env;
use std::process::ExitCode;
use semver::Version;

const USAGE: &str = "usage: semcmp <left> <right>";

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    if args.len() != 2 {
        return Err(USAGE.to_string());
    }

    let left = Version::parse(&args[0])
        .map_err(|error| format!("invalid left version: {error}"))?;
    let right = Version::parse(&args[1])
        .map_err(|error| format!("invalid right version: {error}"))?;

    match left.cmp(&right) {
        Ordering::Greater => println!("{left}"),
        Ordering::Less => println!("{right}"),
        Ordering::Equal => println!("equal"),
    }

    Ok(())
}
