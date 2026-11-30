use crate::CsvError;
use crate::records::AccountRecord;
use payments_domain::Account;
use std::io::Write;

/// Writes accounts in their supplied order and flushes the output.
/// A failed write can leave partial CSV output.
pub fn write_accounts<W: Write>(writer: W, accounts: &[Account]) -> Result<(), CsvError> {
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(writer);
    writer.write_record(["client", "available", "held", "total", "locked"])?;
    for account in accounts {
        writer.serialize(AccountRecord::try_from(account)?)?;
    }
    writer.flush()?;
    Ok(())
}
