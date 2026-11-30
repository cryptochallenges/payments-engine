mod account;
mod commands;
mod deposit;
mod outcome;

use crate::{Account, AccountStatus, Command, DomainError, Transaction};
use account::{Active, Locked, State};

pub use outcome::{IgnoreReason, Outcome, Updates};

impl Account {
    /// Applies a command through the account's current state without performing I/O.
    ///
    /// The account must match the command client. Any transaction snapshot must
    /// match the command transaction identifier.
    pub fn apply(
        self,
        transaction: Option<Transaction>,
        command: Command,
    ) -> Result<Outcome, DomainError> {
        match self.status {
            AccountStatus::Active => Active.apply(self, transaction, command),
            AccountStatus::Locked => Locked.apply(self, transaction, command),
        }
    }
}
