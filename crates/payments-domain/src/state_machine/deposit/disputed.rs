use super::State;
use crate::model::{checked_add, checked_sub};
use crate::state_machine::Outcome;
use crate::{Account, AccountStatus, DepositState, DomainError, Transaction, TransactionKind};

/// A deposit held while its dispute is open.
pub(crate) struct Disputed;

impl State for Disputed {
    /// Returns held funds to available and permits another dispute.
    fn resolve(
        &self,
        mut account: Account,
        mut transaction: Transaction,
    ) -> Result<Outcome, DomainError> {
        account.held = checked_sub(account.held, transaction.amount.value())?;
        account.available = checked_add(account.available, transaction.amount.value())?;
        transaction.kind = TransactionKind::Deposit(DepositState::Posted);
        Outcome::applied(account, transaction)
    }

    /// Removes the held deposit amount and locks the account.
    fn chargeback(
        &self,
        mut account: Account,
        mut transaction: Transaction,
    ) -> Result<Outcome, DomainError> {
        account.held = checked_sub(account.held, transaction.amount.value())?;
        account.status = AccountStatus::Locked;
        transaction.kind = TransactionKind::Deposit(DepositState::ChargedBack);
        Outcome::applied(account, transaction)
    }
}
