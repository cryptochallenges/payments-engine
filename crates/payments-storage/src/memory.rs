use std::collections::HashMap;

use crate::LedgerStore;
use payments_domain::{Account, ClientId, Transaction, TransactionId, Updates};

/// Stores account and transaction snapshots in memory.
#[derive(Default)]
pub struct MemoryStore {
    accounts: HashMap<ClientId, Account>,
    transactions: HashMap<TransactionId, Transaction>,
}

impl LedgerStore for MemoryStore {
    /// Returns an account snapshot, creating a zero account if absent.
    fn ensure_account(&mut self, client: ClientId) -> Account {
        self.accounts
            .entry(client)
            .or_insert_with(|| Account::new(client))
            .clone()
    }

    /// Returns a transaction snapshot by its global identifier.
    fn transaction(&self, tx: TransactionId) -> Option<Transaction> {
        self.transactions.get(&tx).cloned()
    }

    /// Stores both snapshots from one applied command.
    fn apply(&mut self, updates: Updates) {
        self.accounts
            .insert(updates.account.client, updates.account);
        self.transactions
            .insert(updates.transaction.tx, updates.transaction);
    }

    /// Returns snapshots of every account in any order.
    fn accounts(&self) -> Vec<Account> {
        self.accounts.values().cloned().collect()
    }
}
