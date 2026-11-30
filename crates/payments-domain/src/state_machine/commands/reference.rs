use crate::state_machine::IgnoreReason;
use crate::state_machine::deposit::{ChargedBack, Disputed, Posted, State};
use crate::{ClientId, DepositState, Transaction, TransactionKind};

/// A deposit whose owner and eligibility have been checked.
pub(super) struct ReferencedDeposit {
    /// The referenced deposit snapshot.
    pub(super) transaction: Transaction,
    /// The behavior for the deposit's current state.
    pub(super) state: &'static dyn State,
}

impl ReferencedDeposit {
    /// Checks the reference and selects its current state behavior.
    pub(super) fn new(
        transaction: Option<Transaction>,
        client: ClientId,
    ) -> Result<Self, IgnoreReason> {
        let transaction = transaction.ok_or(IgnoreReason::MissingTransaction)?;
        if transaction.client != client {
            return Err(IgnoreReason::WrongOwner);
        }
        let TransactionKind::Deposit(state) = transaction.kind else {
            return Err(IgnoreReason::IneligibleTransaction);
        };
        let state: &'static dyn State = match state {
            DepositState::Posted => &Posted,
            DepositState::Disputed => &Disputed,
            DepositState::ChargedBack => &ChargedBack,
        };
        Ok(Self { transaction, state })
    }
}
