mod error;
mod ulid;

use std::env;
use std::process::ExitCode;

use error::UlidError;

const MAX_COUNT: u64 = 1000;

struct Options {
    count: u64,
    parse: Option<String>,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<(), UlidError> {
    let options = parse_args(args)?;
    if let Some(text) = options.parse {
        let value = ulid::decode(&text)?;
        let stamp = ulid::timestamp_ms(value);
        println!("ulid      {}", ulid::encode(value));
        println!("timestamp {stamp}");
        println!("datetime  {}", ulid::format_timestamp(stamp));
        return Ok(());
    }
    let mut rng = ulid::Rng::from_entropy();
    for _ in 0..options.count {
        let value = ulid::generate(&mut rng);
        println!("{}", ulid::encode(value));
    }
    Ok(())
}

fn parse_args(args: &[String]) -> Result<Options, UlidError> {
    let mut options = Options {
        count: 1,
        parse: None,
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--count" | "-c" => {
                let raw = next_value(args, index, "--count")?;
                let value: u64 = raw.parse().map_err(|_| UlidError::BadCount { value: 0 })?;
                if value == 0 || value > MAX_COUNT {
                    return Err(UlidError::BadCount { value });
                }
                options.count = value;
                index += 2;
            }
            "--parse" | "-p" => {
                options.parse = Some(next_value(args, index, "--parse")?.to_string());
                index += 2;
            }
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            other => return Err(UlidError::UnknownFlag { flag: other.to_string() }),
        }
    }
    Ok(options)
}

fn next_value<'a>(args: &'a [String], index: usize, flag: &str) -> Result<&'a str, UlidError> {
    args.get(index + 1)
        .map(|value| value.as_str())
        .ok_or_else(|| UlidError::MissingValue { flag: flag.to_string() })
}

fn print_help() {
    println!("ulid - generate and parse ULIDs");
    println!();
    println!("usage: ulid [--count N] [--parse ULID]");
    println!();
    println!("  -c, --count N   number of ids to print (1..1000, default 1)");
    println!("  -p, --parse U   decode a 26 character id and show its timestamp");
    println!("  -h, --help      print this summary");
}
