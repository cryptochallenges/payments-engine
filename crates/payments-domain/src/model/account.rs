use super::{ClientId, checked_add};
use crate::{Decimal, DomainError};

/// Whether an account accepts commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountStatus {
    /// The account accepts commands.
    Active,
    /// A chargeback has locked the account.
    Locked,
}

/// The balances and status of one client account.
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    /// The client who owns the account.
    pub client: ClientId,
    /// Funds available for withdrawal, at scale four.
    pub available: Decimal,
    /// Funds held for disputes, at scale four.
    pub held: Decimal,
    /// Whether the account accepts commands.
    pub status: AccountStatus,
}

impl Account {
    /// Creates an active account with zero balances at scale four.
    pub fn new(client: ClientId) -> Self {
        Self {
            client,
            available: Decimal::new(0, 4),
            held: Decimal::new(0, 4),
            status: AccountStatus::Active,
        }
    }

    /// Adds available and held funds without losing precision.
    pub fn total(&self) -> Result<Decimal, DomainError> {
        checked_add(self.available, self.held)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Amount;

    #[test]
    fn new_account_starts_active_with_zero_balances_at_scale_four() {
        let account = Account::new(ClientId(42));

        assert_eq!(account.client, ClientId(42));
        assert_eq!(account.status, AccountStatus::Active);
        assert_eq!(account.available.to_string(), "0.0000");
        assert_eq!(account.held.to_string(), "0.0000");
    }

    #[test]
    fn account_total_includes_negative_available_balances() {
        let account = Account {
            client: ClientId(42),
            available: -Amount::parse("2.5000").unwrap().value(),
            held: Amount::parse("3.7500").unwrap().value(),
            status: AccountStatus::Active,
        };

        assert_eq!(account.total().unwrap().to_string(), "1.2500");
    }

    #[test]
    fn account_total_rejects_precision_loss() {
        let account = Account {
            client: ClientId(42),
            available: Amount::parse("7922816251426433759354395.0335")
                .unwrap()
                .value(),
            held: Amount::parse("0.0001").unwrap().value(),
            status: AccountStatus::Active,
        };

        assert!(matches!(
            account.total(),
            Err(DomainError::ArithmeticOverflow | DomainError::PrecisionLoss)
        ));
    }
}
