use crate::{Account, DomainError, Transaction};

/// The account and transaction snapshots to persist after a command.
#[derive(Debug, Clone, PartialEq)]
pub struct Updates {
    /// The updated account.
    pub account: Account,
    /// The new or updated transaction.
    pub transaction: Transaction,
}

/// Why a command leaves the account and transaction unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IgnoreReason {
    /// The account is locked.
    LockedAccount,
    /// The original transaction identifier is already recorded.
    DuplicateTransaction,
    /// Available funds cannot cover the withdrawal.
    InsufficientFunds,
    /// The referenced transaction does not exist.
    MissingTransaction,
    /// The referenced transaction belongs to another client.
    WrongOwner,
    /// The referenced transaction is a withdrawal.
    IneligibleTransaction,
    /// The deposit state does not accept the command.
    InvalidState,
}

/// The result of applying a command to snapshots.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The snapshots changed and can be persisted together.
    Applied(Updates),
    /// The command leaves the snapshots unchanged.
    Ignored(IgnoreReason),
}

impl Outcome {
    /// Checks the total before returning snapshots that can be persisted.
    pub(super) fn applied(account: Account, transaction: Transaction) -> Result<Self, DomainError> {
        account.total()?;
        Ok(Self::Applied(Updates {
            account,
            transaction,
        }))
    }
}
