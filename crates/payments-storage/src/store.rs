use payments_domain::{Account, ClientId, Transaction, TransactionId, Updates};

/// Stores account and transaction snapshots without I/O failures.
pub trait LedgerStore {
    /// Returns an owned account snapshot, creating a zero account if absent.
    fn ensure_account(&mut self, client: ClientId) -> Account;

    /// Returns an owned transaction snapshot by its global identifier.
    fn transaction(&self, tx: TransactionId) -> Option<Transaction>;

    /// Persists both snapshots from one applied command together.
    fn apply(&mut self, updates: Updates);

    /// Returns owned snapshots of all accounts in any order.
    fn accounts(&self) -> Vec<Account>;
}
