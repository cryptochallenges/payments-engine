//! In-memory storage for account and transaction snapshots.

mod memory;
mod store;

pub use memory::MemoryStore;
pub use store::LedgerStore;
