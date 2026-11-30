use super::State;
use crate::state_machine::{IgnoreReason, Outcome};
use crate::{Account, Command, DomainError, Transaction};

/// An account that a chargeback has locked.
pub(crate) struct Locked;

impl State for Locked {
    /// Ignores every command before transaction or balance checks.
    fn apply(
        self,
        _account: Account,
        _transaction: Option<Transaction>,
        _command: Command,
    ) -> Result<Outcome, DomainError> {
        Ok(Outcome::Ignored(IgnoreReason::LockedAccount))
    }
}
