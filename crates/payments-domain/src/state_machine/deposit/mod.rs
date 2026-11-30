mod charged_back;
mod disputed;
mod posted;

use super::{IgnoreReason, Outcome};
use crate::{Account, DomainError, Transaction};

pub(super) use charged_back::ChargedBack;
pub(super) use disputed::Disputed;
pub(super) use posted::Posted;

/// Owns the allowed transitions from a deposit's current state.
pub(super) trait State {
    /// Holds the deposit when the current state permits a dispute.
    fn dispute(
        &self,
        _account: Account,
        _transaction: Transaction,
    ) -> Result<Outcome, DomainError> {
        Ok(Outcome::Ignored(IgnoreReason::InvalidState))
    }

    /// Releases the deposit when the current state permits resolution.
    fn resolve(
        &self,
        _account: Account,
        _transaction: Transaction,
    ) -> Result<Outcome, DomainError> {
        Ok(Outcome::Ignored(IgnoreReason::InvalidState))
    }

    /// Reverses the deposit when the current state permits a chargeback.
    fn chargeback(
        &self,
        _account: Account,
        _transaction: Transaction,
    ) -> Result<Outcome, DomainError> {
        Ok(Outcome::Ignored(IgnoreReason::InvalidState))
    }
}
