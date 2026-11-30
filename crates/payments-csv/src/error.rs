use payments_domain::DomainError;
use std::io;

/// A failed CSV read, field check, or account write.
#[derive(Debug, thiserror::Error)]
pub enum CsvError {
    /// The header differs from the required ordered columns.
    #[error("invalid CSV header{}: expected type,client,tx,amount", line_context(*.line))]
    InvalidHeader { line: Option<u64> },
    /// A record has an invalid field count.
    #[error("invalid record{}: expected {expected} fields, found {actual}", line_context(*.line))]
    InvalidRecord {
        line: Option<u64>,
        expected: &'static str,
        actual: usize,
    },
    /// The record names an unknown command.
    #[error("unknown command type {kind:?}{}, column type", line_context(*.line))]
    UnknownType { line: Option<u64>, kind: String },
    /// An identifier cannot be parsed within its integer range.
    #[error("invalid {column}{}: {source}", line_context(*.line))]
    InvalidId {
        line: Option<u64>,
        column: &'static str,
        #[source]
        source: csv::Error,
    },
    /// A payment amount fails domain checks.
    #[error("invalid amount{}, column amount: {source}", line_context(*.line))]
    InvalidAmount {
        line: Option<u64>,
        #[source]
        source: DomainError,
    },
    /// An account total fails checked arithmetic.
    #[error("invalid balance for client {client}: {source}")]
    InvalidBalance {
        client: u16,
        #[source]
        source: DomainError,
    },
    /// The CSV parser or encoder failed.
    #[error("CSV operation failed: {0}")]
    Csv(#[from] csv::Error),
    /// The output writer failed to flush.
    #[error("output I/O failed: {0}")]
    Io(#[from] io::Error),
}

/// Formats a record location when the parser supplies one.
fn line_context(line: Option<u64>) -> String {
    line.map(|line| format!(" at line {line}"))
        .unwrap_or_default()
}
