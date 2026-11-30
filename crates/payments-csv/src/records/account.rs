use crate::CsvError;
use payments_domain::{Account, AccountStatus, Decimal};
use serde::Serialize;

/// The account fields that Serde writes to CSV.
#[derive(Serialize)]
pub(crate) struct AccountRecord {
    client: u16,
    available: Decimal,
    held: Decimal,
    total: Decimal,
    locked: bool,
}

impl TryFrom<&Account> for AccountRecord {
    type Error = CsvError;

    /// Checks the total and copies the account's output fields.
    fn try_from(account: &Account) -> Result<Self, Self::Error> {
        let total = account.total().map_err(|source| CsvError::InvalidBalance {
            client: account.client.0,
            source,
        })?;
        Ok(Self {
            client: account.client.0,
            available: account.available,
            held: account.held,
            total,
            locked: account.status == AccountStatus::Locked,
        })
    }
}
