mod error;
mod table;

use std::env;
use std::process;

use error::MountError;
use table::{Filter, DEFAULT_TABLE};

const USAGE: &str = "\
mounts - print mounted filesystems filtered by type and options

usage: mounts [options]

options:
  -t, --type <fs>     keep rows whose filesystem type matches
  -o, --option <opt>  keep rows that carry the mount option
  -u, --under <path>  keep rows mounted at or below the path
  -f, --table <path>  read this table instead of /proc/self/mounts
  -c, --count         print the number of matching rows only
  -h, --help          print this message
";

#[derive(Debug, Default)]
struct Args {
    filter: Filter,
    table: Option<String>,
    count_only: bool,
}

fn next_value<I: Iterator<Item = String>>(it: &mut I, flag: &str) -> Result<String, MountError> {
    match it.next() {
        Some(value) => Ok(value),
        None => Err(MountError::Usage(format!("{} expects a value", flag))),
    }
}

fn parse_args<I>(argv: I) -> Result<Args, MountError>
where
    I: IntoIterator<Item = String>,
{
    let mut args = Args::default();
    let mut it = argv.into_iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "-t" | "--type" => {
                args.filter.fs_type = Some(next_value(&mut it, flag.as_str())?);
            }
            "-o" | "--option" => {
                args.filter.option = Some(next_value(&mut it, flag.as_str())?);
            }
            "-u" | "--under" => {
                args.filter.mount_point_prefix = Some(next_value(&mut it, flag.as_str())?);
            }
            "-f" | "--table" => {
                args.table = Some(next_value(&mut it, flag.as_str())?);
            }
            "-c" | "--count" => args.count_only = true,
            other => {
                return Err(MountError::Usage(format!("unrecognized flag: {}", other)));
            }
        }
    }
    Ok(args)
}

fn run(args: &Args) -> Result<i32, MountError> {
    let path = args
        .table
        .clone()
        .unwrap_or_else(|| DEFAULT_TABLE.to_string());
    let entries = table::load_table(&path)?;
    let selected = table::apply(&entries, &args.filter);
    if args.count_only {
        println!("{}", selected.len());
        return Ok(0);
    }
    for entry in selected {
        println!("{}", entry);
    }
    Ok(0)
}

fn main() {
    let argv: Vec<String> = env::args().skip(1).collect();
    if argv.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{}", USAGE);
        return;
    }
    let code = match parse_args(argv).and_then(|args| run(&args)) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("mounts: {}", err);
            err.exit_code()
        }
    };
    process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_type_and_option() {
        let args = parse_args(["--type", "ext4", "--option", "ro"].map(String::from)).unwrap();
        assert_eq!(args.filter.fs_type.as_deref(), Some("ext4"));
        assert_eq!(args.filter.option.as_deref(), Some("ro"));
        assert!(!args.count_only);
    }

    #[test]
    fn parses_table_and_count() {
        let args = parse_args(["-f", "./fstab.sample", "-c"].map(String::from)).unwrap();
        assert_eq!(args.table.as_deref(), Some("./fstab.sample"));
        assert!(args.count_only);
    }

    #[test]
    fn missing_value_is_reported() {
        let err = parse_args(["--type"].map(String::from)).unwrap_err();
        assert_eq!(err.exit_code(), 4);
    }

    #[test]
    fn unknown_flag_is_reported() {
        let err = parse_args(["--colour"].map(String::from)).unwrap_err();
        assert!(matches!(err, MountError::Usage(_)));
    }
}
