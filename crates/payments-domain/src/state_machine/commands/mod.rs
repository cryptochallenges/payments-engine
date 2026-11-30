mod chargeback;
mod deposit;
mod dispute;
mod reference;
mod resolve;
mod withdrawal;

use super::Outcome;
use crate::{Account, DomainError, Transaction};

pub(super) use chargeback::Chargeback;
pub(super) use deposit::Deposit;
pub(super) use dispute::Dispute;
use reference::ReferencedDeposit;
pub(super) use resolve::Resolve;
pub(super) use withdrawal::Withdrawal;

/// Handles one command after the account accepts it.
pub(super) trait Handler {
    /// Calculates changes from the account and transaction snapshots.
    fn apply(
        self,
        account: Account,
        transaction: Option<Transaction>,
    ) -> Result<Outcome, DomainError>;
}
