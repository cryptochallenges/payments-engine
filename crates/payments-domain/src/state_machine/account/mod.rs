mod active;
mod locked;

use super::Outcome;
use crate::{Account, Command, DomainError, Transaction};

pub(super) use active::Active;
pub(super) use locked::Locked;

/// Defines how the account's current state handles a command.
pub(super) trait State {
    /// Applies a command to the account and an optional transaction snapshot.
    fn apply(
        self,
        account: Account,
        transaction: Option<Transaction>,
        command: Command,
    ) -> Result<Outcome, DomainError>;
}
