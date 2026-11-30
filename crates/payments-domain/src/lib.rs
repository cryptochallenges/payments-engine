//! Values and checked arithmetic for client payments.

mod error;
mod model;
mod state_machine;

pub use error::DomainError;
pub use model::{
    Account, AccountStatus, Amount, ClientId, Command, DepositState, Transaction, TransactionId,
    TransactionKind,
};
pub use rust_decimal::Decimal;

pub use state_machine::{IgnoreReason, Outcome, Updates};
