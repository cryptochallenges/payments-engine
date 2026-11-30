use super::Handler;
use crate::model::checked_sub;
use crate::state_machine::{IgnoreReason, Outcome};
use crate::{Account, Amount, ClientId, DomainError, Transaction, TransactionId, TransactionKind};

/// Withdraws available funds from an active account.
pub(crate) struct Withdrawal {
    /// The client withdrawing funds.
    pub(crate) client: ClientId,
    /// The identifier of the new transaction.
    pub(crate) tx: TransactionId,
    /// The amount to withdraw.
    pub(crate) amount: Amount,
}

impl Handler for Withdrawal {
    /// Checks duplicates and available funds before debiting the account.
    fn apply(
        self,
        mut account: Account,
        transaction: Option<Transaction>,
    ) -> Result<Outcome, DomainError> {
        if transaction.is_some() {
            return Ok(Outcome::Ignored(IgnoreReason::DuplicateTransaction));
        }
        if account.available < self.amount.value() {
            return Ok(Outcome::Ignored(IgnoreReason::InsufficientFunds));
        }
        account.available = checked_sub(account.available, self.amount.value())?;
        Outcome::applied(
            account,
            Transaction {
                tx: self.tx,
                client: self.client,
                amount: self.amount,
                kind: TransactionKind::Withdrawal,
            },
        )
    }
}
