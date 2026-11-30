use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, process};

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_payments-cli"))
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn writes_the_expected_account_csv() {
    let output = cli().arg(fixture("transactions.csv")).output().unwrap();

    assert!(output.status.success(), "{:?}", output);
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, include_bytes!("fixtures/accounts.csv"));
}

#[test]
fn rejects_a_missing_input_argument() {
    let output = cli().output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage:"));
}

#[test]
fn rejects_an_extra_argument() {
    let output = cli()
        .arg(fixture("transactions.csv"))
        .arg("extra")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage:"));
}

#[test]
fn reports_a_missing_input_file() {
    let path = env::temp_dir().join(format!("payments-cli-missing-{}.csv", process::id()));
    let output = cli().arg(&path).output().unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains(&*path.to_string_lossy()));
}

#[test]
fn emits_no_csv_when_a_later_record_is_malformed() {
    let path = env::temp_dir().join(format!("payments-cli-malformed-{}.csv", process::id()));
    fs::write(
        &path,
        "type,client,tx,amount\ndeposit,1,10,10\ndeposit,2,11,bad\n",
    )
    .unwrap();
    let output = cli().arg(&path).output();
    fs::remove_file(&path).unwrap();
    let output = output.unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(diagnostic.contains(&*path.to_string_lossy()));
    assert!(diagnostic.contains("line 3"));
}
