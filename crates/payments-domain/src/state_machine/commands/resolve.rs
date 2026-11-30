use super::{Handler, ReferencedDeposit};
use crate::state_machine::Outcome;
use crate::{Account, ClientId, DomainError, Transaction};

/// Resolves a dispute for the client's referenced deposit.
pub(crate) struct Resolve {
    /// The client who owns the deposit.
    pub(crate) client: ClientId,
}

impl Handler for Resolve {
    /// Delegates a valid reference to its deposit state.
    fn apply(
        self,
        account: Account,
        transaction: Option<Transaction>,
    ) -> Result<Outcome, DomainError> {
        match ReferencedDeposit::new(transaction, self.client) {
            Ok(deposit) => deposit.state.resolve(account, deposit.transaction),
            Err(reason) => Ok(Outcome::Ignored(reason)),
        }
    }
}
