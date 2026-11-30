use super::State;
use crate::model::{checked_add, checked_sub};
use crate::state_machine::Outcome;
use crate::{Account, DepositState, DomainError, Transaction, TransactionKind};

/// A deposit credited to the account and available for dispute.
pub(crate) struct Posted;

impl State for Posted {
    /// Holds the full deposit amount, including funds already spent.
    fn dispute(
        &self,
        mut account: Account,
        mut transaction: Transaction,
    ) -> Result<Outcome, DomainError> {
        account.available = checked_sub(account.available, transaction.amount.value())?;
        account.held = checked_add(account.held, transaction.amount.value())?;
        transaction.kind = TransactionKind::Deposit(DepositState::Disputed);
        Outcome::applied(account, transaction)
    }
}
