use super::{Handler, ReferencedDeposit};
use crate::state_machine::Outcome;
use crate::{Account, ClientId, DomainError, Transaction};

/// Reverses a disputed deposit for its client.
pub(crate) struct Chargeback {
    /// The client who owns the deposit.
    pub(crate) client: ClientId,
}

impl Handler for Chargeback {
    /// Delegates a valid reference to its deposit state.
    fn apply(
        self,
        account: Account,
        transaction: Option<Transaction>,
    ) -> Result<Outcome, DomainError> {
        match ReferencedDeposit::new(transaction, self.client) {
            Ok(deposit) => deposit.state.chargeback(account, deposit.transaction),
            Err(reason) => Ok(Outcome::Ignored(reason)),
        }
    }
}
