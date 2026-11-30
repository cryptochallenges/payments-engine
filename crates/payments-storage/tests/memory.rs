use payments_domain::{
    Account, Amount, ClientId, Command, DepositState, Outcome, TransactionId, TransactionKind,
    Updates,
};
use payments_storage::{LedgerStore, MemoryStore};

fn updates(account: Account, command: Command, store: &MemoryStore) -> Updates {
    match account
        .apply(store.transaction(command.tx()), command)
        .unwrap()
    {
        Outcome::Applied(updates) => updates,
        Outcome::Ignored(reason) => panic!("expected applied command, got {reason:?}"),
    }
}

fn deposit(account: Account, tx: TransactionId, store: &MemoryStore) -> Updates {
    let command = Command::Deposit {
        client: account.client,
        tx,
        amount: Amount::parse("12.5000").unwrap(),
    };
    updates(account, command, store)
}

#[test]
fn default_store_has_no_accounts_or_transactions() {
    let store = MemoryStore::default();

    assert!(store.accounts().is_empty());
    assert_eq!(store.transaction(TransactionId(1)), None);
}

#[test]
fn repeated_ensure_preserves_stored_balances() {
    let client = ClientId(7);
    let mut store = MemoryStore::default();
    let account = store.ensure_account(client);
    assert_eq!(account, Account::new(client));
    let deposited = deposit(account, TransactionId(10), &store);
    let expected = deposited.account.clone();
    store.apply(deposited);

    assert_eq!(store.ensure_account(client), expected);
    assert_eq!(store.ensure_account(client), expected);
    assert_eq!(store.accounts(), vec![expected]);
}

#[test]
fn maximum_identifiers_can_be_stored_and_looked_up() {
    let client = ClientId(u16::MAX);
    let tx = TransactionId(u32::MAX);
    let mut store = MemoryStore::default();
    let account = store.ensure_account(client);
    let deposited = deposit(account, tx, &store);
    let expected = deposited.clone();

    store.apply(deposited);

    assert_eq!(store.ensure_account(client), expected.account);
    assert_eq!(store.transaction(tx), Some(expected.transaction));
    assert_eq!(store.transaction(TransactionId(u32::MAX - 1)), None);
}

#[test]
fn transaction_lookup_uses_the_global_identifier() {
    let owner = ClientId(7);
    let other_client = ClientId(8);
    let tx = TransactionId(10);
    let mut store = MemoryStore::default();
    let account = store.ensure_account(owner);
    let deposited = deposit(account, tx, &store);
    let expected = deposited.transaction.clone();
    store.apply(deposited);
    store.ensure_account(other_client);

    assert_eq!(store.transaction(tx), Some(expected));
    assert_eq!(
        store.ensure_account(other_client),
        Account::new(other_client)
    );
}

#[test]
fn account_reads_are_independent_snapshots() {
    let client = ClientId(7);
    let mut store = MemoryStore::default();
    let mut ensured = store.ensure_account(client);
    ensured.available = Amount::parse("99").unwrap().value();
    let mut listed = store.accounts();
    listed[0].held = Amount::parse("25").unwrap().value();
    listed.clear();

    assert_ne!(ensured, Account::new(client));
    assert_eq!(store.ensure_account(client), Account::new(client));
    assert_eq!(store.accounts(), vec![Account::new(client)]);
}

#[test]
fn transaction_reads_are_independent_snapshots() {
    let client = ClientId(7);
    let tx = TransactionId(10);
    let mut store = MemoryStore::default();
    let account = store.ensure_account(client);
    let deposited = deposit(account, tx, &store);
    let expected = deposited.transaction.clone();
    store.apply(deposited);
    let mut snapshot = store.transaction(tx).unwrap();

    snapshot.client = ClientId(8);
    snapshot.kind = TransactionKind::Deposit(DepositState::Disputed);
    snapshot.amount = Amount::parse("99").unwrap();

    assert_ne!(snapshot, expected);
    assert_eq!(store.transaction(tx), Some(expected));
}

#[test]
fn applying_a_dispute_replaces_the_deposit_and_updates_its_account() {
    let client = ClientId(7);
    let tx = TransactionId(10);
    let mut store = MemoryStore::default();
    let account = store.ensure_account(client);
    let deposited = deposit(account, tx, &store);
    let posted = deposited.clone();
    store.apply(deposited);
    assert_eq!(store.ensure_account(client), posted.account);
    assert_eq!(store.transaction(tx), Some(posted.transaction));
    let account = store.ensure_account(client);
    let disputed = updates(account, Command::Dispute { client, tx }, &store);
    let expected = disputed.clone();

    store.apply(disputed);

    assert_eq!(store.ensure_account(client), expected.account);
    assert_eq!(store.transaction(tx), Some(expected.transaction));
    assert_eq!(store.ensure_account(client).available.to_string(), "0.0000");
    assert_eq!(store.ensure_account(client).held.to_string(), "12.5000");
    assert_eq!(
        store.transaction(tx).unwrap().kind,
        TransactionKind::Deposit(DepositState::Disputed)
    );
    assert_eq!(store.accounts().len(), 1);
}

#[test]
fn accounts_returns_every_account_without_transaction_records() {
    let mut store = MemoryStore::default();
    let mut expected = Vec::new();
    for client in [ClientId(9), ClientId(1), ClientId(u16::MAX), ClientId(0)] {
        let account = store.ensure_account(client);
        let deposited = deposit(account, TransactionId(u32::from(client.0)), &store);
        expected.push(deposited.account.clone());
        store.apply(deposited);
    }
    let mut actual = store.accounts();
    actual.sort_by_key(|account| account.client);
    expected.sort_by_key(|account| account.client);

    assert_eq!(actual, expected);
}
