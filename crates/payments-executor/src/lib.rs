//! Processes commands in order through an injected ledger store.

mod error;

use payments_domain::{Account, Command, Outcome};
use payments_storage::LedgerStore;
use std::error::Error;

pub use error::ExecutorError;

/// Processes commands and returns all accounts sorted by client identifier.
///
/// Creates the command's account before calculating its outcome. An ignored
/// command keeps that account with its existing balances. Each applied update
/// is stored before the next input item is read.
///
/// Returns the first input or domain error immediately. Earlier updates remain
/// in the store, and the final account query occurs only after successful input.
pub fn execute<I, E, S>(commands: I, store: &mut S) -> Result<Vec<Account>, ExecutorError<E>>
where
    I: IntoIterator<Item = Result<Command, E>>,
    E: Error + 'static,
    S: LedgerStore,
{
    for item in commands {
        let command = item.map_err(ExecutorError::Input)?;
        let client = command.client();
        let tx = command.tx();
        let account = store.ensure_account(client);
        let transaction = store.transaction(tx);
        let outcome = account
            .apply(transaction, command)
            .map_err(|source| ExecutorError::Domain { client, tx, source })?;
        if let Outcome::Applied(updates) = outcome {
            store.apply(updates);
        }
    }

    let mut accounts = store.accounts();
    accounts.sort_by_key(|account| account.client);
    Ok(accounts)
}
