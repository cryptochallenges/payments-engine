use crate::CsvError;
use payments_domain::{Amount, ClientId, Command, TransactionId};
use serde::Deserialize;

/// The typed fields of one CSV command.
#[derive(Deserialize)]
pub(crate) struct InputRecord<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    client: u16,
    tx: u32,
    #[serde(default)]
    amount: Option<&'a str>,
}

impl InputRecord<'_> {
    /// Deserializes a record and checks its domain values.
    pub(crate) fn command(record: &csv::StringRecord) -> Result<Command, CsvError> {
        let line = record.position().map(csv::Position::line);
        let kind = record.get(0).unwrap_or_default();
        let payment = matches!(kind, "deposit" | "withdrawal");
        if !(3..=4).contains(&record.len()) || (payment && record.len() != 4) {
            return Err(CsvError::InvalidRecord {
                line,
                expected: if payment { "4" } else { "3 or 4" },
                actual: record.len(),
            });
        }
        if !matches!(
            kind,
            "deposit" | "withdrawal" | "dispute" | "resolve" | "chargeback"
        ) {
            return Err(CsvError::UnknownType {
                line,
                kind: kind.to_owned(),
            });
        }
        let input: InputRecord<'_> = record.deserialize(None).map_err(|source| {
            let column = match source.kind() {
                csv::ErrorKind::Deserialize { err, .. } => match err.field() {
                    Some(1) => Some("client"),
                    Some(2) => Some("tx"),
                    _ => None,
                },
                _ => None,
            };
            match column {
                Some(column) => CsvError::InvalidId {
                    line,
                    column,
                    source,
                },
                None => CsvError::Csv(source),
            }
        })?;
        let client = ClientId(input.client);
        let tx = TransactionId(input.tx);
        match input.kind {
            "deposit" | "withdrawal" => {
                let amount = Amount::parse(input.amount.unwrap_or_default())
                    .map_err(|source| CsvError::InvalidAmount { line, source })?;
                if input.kind == "deposit" {
                    Ok(Command::Deposit { client, tx, amount })
                } else {
                    Ok(Command::Withdrawal { client, tx, amount })
                }
            }
            "dispute" => Ok(Command::Dispute { client, tx }),
            "resolve" => Ok(Command::Resolve { client, tx }),
            "chargeback" => Ok(Command::Chargeback { client, tx }),
            _ => unreachable!("command type was checked before deserialization"),
        }
    }
}
