use std::fs::File;
use std::path::Path;
use std::process::ExitCode;
use std::{env, io};

use anyhow::{Context, Result};
use payments_csv::{CsvInput, write_accounts};
use payments_executor::execute;
use payments_storage::MemoryStore;

/// Runs the command and reports errors to standard error.
fn main() -> ExitCode {
    let mut arguments = env::args_os().skip(1);
    let (Some(path), None) = (arguments.next(), arguments.next()) else {
        eprintln!("Usage: payments-cli <input.csv>");
        return ExitCode::from(2);
    };

    if let Err(error) = run(Path::new(&path)) {
        eprintln!("{error:#}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

/// Processes the input file and writes the resulting accounts to standard output.
fn run(path: &Path) -> Result<()> {
    let file = File::open(path).with_context(|| format!("open input file {}", path.display()))?;
    let input =
        CsvInput::new(file).with_context(|| format!("read CSV header from {}", path.display()))?;
    let mut store = MemoryStore::default();
    let accounts = execute(input, &mut store)
        .with_context(|| format!("process input file {}", path.display()))?;

    write_accounts(io::stdout().lock(), &accounts)
        .with_context(|| format!("write account CSV to stdout for {}", path.display()))
}
