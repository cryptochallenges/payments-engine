use super::Handler;
use crate::model::checked_add;
use crate::state_machine::{IgnoreReason, Outcome};
use crate::{
    Account, Amount, ClientId, DepositState, DomainError, Transaction, TransactionId,
    TransactionKind,
};

/// Credits a new deposit to an active account.
pub(crate) struct Deposit {
    /// The client receiving the deposit.
    pub(crate) client: ClientId,
    /// The identifier of the new transaction.
    pub(crate) tx: TransactionId,
    /// The amount to credit.
    pub(crate) amount: Amount,
}

impl Handler for Deposit {
    /// Rejects duplicate identifiers before crediting the deposit.
    fn apply(
        self,
        mut account: Account,
        transaction: Option<Transaction>,
    ) -> Result<Outcome, DomainError> {
        if transaction.is_some() {
            return Ok(Outcome::Ignored(IgnoreReason::DuplicateTransaction));
        }
        account.available = checked_add(account.available, self.amount.value())?;
        Outcome::applied(
            account,
            Transaction {
                tx: self.tx,
                client: self.client,
                amount: self.amount,
                kind: TransactionKind::Deposit(DepositState::Posted),
            },
        )
    }
}
