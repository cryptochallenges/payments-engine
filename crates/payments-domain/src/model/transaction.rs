use super::{Amount, ClientId, TransactionId};

/// The current state of a deposit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepositState {
    /// The deposit has been credited to the account.
    Posted,
    /// The deposit is held while a dispute is open.
    Disputed,
    /// The disputed deposit has been reversed.
    ChargedBack,
}

/// The kind and state of a recorded transaction.
#[derive(Debug, Clone, PartialEq)]
pub enum TransactionKind {
    /// A deposit with its current state.
    Deposit(DepositState),
    /// A withdrawal from available funds.
    Withdrawal,
}

/// A deposit or withdrawal recorded for a client.
#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    /// The identifier of the transaction.
    pub tx: TransactionId,
    /// The client who owns the transaction.
    pub client: ClientId,
    /// The positive amount of the transaction.
    pub amount: Amount,
    /// The transaction kind and current state.
    pub kind: TransactionKind,
}
