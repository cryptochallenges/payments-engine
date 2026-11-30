use std::{cell::RefCell, collections::BTreeMap, convert::Infallible, error::Error, io};

use payments_domain::{
    Account, AccountStatus, Amount, ClientId, Command, DepositState, DomainError, Transaction,
    TransactionId, TransactionKind, Updates,
};
use payments_executor::{ExecutorError, execute};
use payments_storage::LedgerStore;

#[derive(Debug, PartialEq)]
enum Call {
    Ensure(ClientId),
    Transaction(TransactionId),
    Apply(ClientId, TransactionId),
    Accounts,
}

#[derive(Default)]
struct FakeStore {
    accounts: BTreeMap<ClientId, Account>,
    transactions: BTreeMap<TransactionId, Transaction>,
    calls: RefCell<Vec<Call>>,
}

impl LedgerStore for FakeStore {
    fn ensure_account(&mut self, client: ClientId) -> Account {
        self.calls.borrow_mut().push(Call::Ensure(client));
        self.accounts
            .entry(client)
            .or_insert_with(|| Account::new(client))
            .clone()
    }

    fn transaction(&self, tx: TransactionId) -> Option<Transaction> {
        self.calls.borrow_mut().push(Call::Transaction(tx));
        self.transactions.get(&tx).cloned()
    }

    fn apply(&mut self, updates: Updates) {
        self.calls
            .borrow_mut()
            .push(Call::Apply(updates.account.client, updates.transaction.tx));
        self.accounts
            .insert(updates.account.client, updates.account);
        self.transactions
            .insert(updates.transaction.tx, updates.transaction);
    }

    fn accounts(&self) -> Vec<Account> {
        self.calls.borrow_mut().push(Call::Accounts);
        self.accounts.values().rev().cloned().collect()
    }
}

fn amount(value: &str) -> Amount {
    Amount::parse(value).unwrap()
}

fn deposit(client: u16, tx: u32, value: &str) -> Command {
    Command::Deposit {
        client: ClientId(client),
        tx: TransactionId(tx),
        amount: amount(value),
    }
}

fn withdrawal(client: u16, tx: u32, value: &str) -> Command {
    Command::Withdrawal {
        client: ClientId(client),
        tx: TransactionId(tx),
        amount: amount(value),
    }
}

fn process(commands: Vec<Command>, store: &mut FakeStore) -> Vec<Account> {
    execute(commands.into_iter().map(Ok::<_, Infallible>), store).unwrap()
}

#[test]
fn commands_use_the_previous_records_balances_in_input_order() {
    let mut store = FakeStore::default();
    let accounts = process(
        vec![
            deposit(1, 10, "10"),
            withdrawal(1, 11, "7"),
            Command::Dispute {
                client: ClientId(1),
                tx: TransactionId(10),
            },
            withdrawal(1, 12, "1"),
        ],
        &mut store,
    );

    assert_eq!(accounts[0].available.to_string(), "-7.0000");
    assert_eq!(accounts[0].held.to_string(), "10.0000");
    assert_eq!(accounts[0].total().unwrap().to_string(), "3.0000");
    assert_eq!(store.transactions.len(), 2);
    assert_eq!(
        store.transactions[&TransactionId(10)].kind,
        TransactionKind::Deposit(DepositState::Disputed)
    );
    assert_eq!(
        *store.calls.borrow(),
        vec![
            Call::Ensure(ClientId(1)),
            Call::Transaction(TransactionId(10)),
            Call::Apply(ClientId(1), TransactionId(10)),
            Call::Ensure(ClientId(1)),
            Call::Transaction(TransactionId(11)),
            Call::Apply(ClientId(1), TransactionId(11)),
            Call::Ensure(ClientId(1)),
            Call::Transaction(TransactionId(10)),
            Call::Apply(ClientId(1), TransactionId(10)),
            Call::Ensure(ClientId(1)),
            Call::Transaction(TransactionId(12)),
            Call::Accounts,
        ]
    );
}

#[test]
fn an_ignored_first_withdrawal_keeps_a_zero_account() {
    let mut store = FakeStore::default();

    let accounts = process(vec![withdrawal(7, 10, "1")], &mut store);

    assert_eq!(accounts, vec![Account::new(ClientId(7))]);
    assert!(store.transactions.is_empty());
    assert_eq!(
        *store.calls.borrow(),
        vec![
            Call::Ensure(ClientId(7)),
            Call::Transaction(TransactionId(10)),
            Call::Accounts,
        ]
    );
}

#[test]
fn a_locked_account_ignores_later_commands() {
    let client = ClientId(1);
    let tx = TransactionId(10);
    let mut store = FakeStore::default();

    let accounts = process(
        vec![
            deposit(1, 10, "10"),
            Command::Dispute { client, tx },
            Command::Chargeback { client, tx },
            deposit(1, 11, "2"),
            withdrawal(1, 12, "1"),
            Command::Resolve { client, tx },
        ],
        &mut store,
    );

    assert_eq!(accounts[0].status, AccountStatus::Locked);
    assert_eq!(accounts[0].available.to_string(), "0.0000");
    assert_eq!(accounts[0].held.to_string(), "0.0000");
    assert_eq!(store.transactions.len(), 1);
    assert_eq!(
        store.transactions[&tx].kind,
        TransactionKind::Deposit(DepositState::ChargedBack)
    );
    assert_eq!(
        store
            .calls
            .borrow()
            .iter()
            .filter(|call| matches!(call, Call::Apply(..)))
            .count(),
        3
    );
}

#[test]
fn transaction_identifiers_are_shared_across_clients() {
    let mut store = FakeStore::default();

    let accounts = process(
        vec![
            deposit(1, 10, "10"),
            deposit(2, 10, "5"),
            Command::Dispute {
                client: ClientId(2),
                tx: TransactionId(10),
            },
        ],
        &mut store,
    );

    assert_eq!(accounts[0].available.to_string(), "10.0000");
    assert_eq!(accounts[1], Account::new(ClientId(2)));
    assert_eq!(store.transactions.len(), 1);
    assert_eq!(store.transactions[&TransactionId(10)].client, ClientId(1));
    assert_eq!(
        store.transactions[&TransactionId(10)].kind,
        TransactionKind::Deposit(DepositState::Posted)
    );
}

#[test]
fn output_accounts_are_sorted_by_client() {
    let mut store = FakeStore::default();

    let accounts = process(
        vec![
            deposit(9, 10, "1"),
            deposit(2, 11, "2"),
            deposit(5, 12, "3"),
        ],
        &mut store,
    );

    assert_eq!(
        accounts
            .iter()
            .map(|account| account.client)
            .collect::<Vec<_>>(),
        vec![ClientId(2), ClientId(5), ClientId(9)]
    );
}

#[test]
fn input_failure_stops_before_the_next_record_or_final_account_query() {
    let mut store = FakeStore::default();
    let commands = [
        Ok(deposit(1, 10, "5")),
        Err(io::Error::new(io::ErrorKind::InvalidData, "invalid input")),
    ]
    .into_iter()
    .chain(std::iter::once_with(|| panic!("read past input failure")));

    let error = execute(commands, &mut store).unwrap_err();

    assert!(matches!(&error, ExecutorError::Input(_)));
    assert_eq!(error.source().unwrap().to_string(), "invalid input");
    assert_eq!(store.accounts[&ClientId(1)].available.to_string(), "5.0000");
    assert_eq!(store.transactions.len(), 1);
    assert_eq!(
        *store.calls.borrow(),
        vec![
            Call::Ensure(ClientId(1)),
            Call::Transaction(TransactionId(10)),
            Call::Apply(ClientId(1), TransactionId(10)),
        ]
    );
}

#[test]
fn arithmetic_failure_keeps_prior_records_and_original_snapshots() {
    let client = ClientId(1);
    let tx = TransactionId(10);
    let mut original_account = Account::new(client);
    original_account.held = amount("7922816251426433759354395.0335").value();
    let original_transaction = Transaction {
        client,
        tx,
        amount: amount("0.0001"),
        kind: TransactionKind::Deposit(DepositState::Posted),
    };
    let mut store = FakeStore::default();
    store.accounts.insert(client, original_account.clone());
    store.transactions.insert(tx, original_transaction.clone());
    let commands = [deposit(2, 11, "5"), Command::Dispute { client, tx }]
        .into_iter()
        .map(Ok::<_, Infallible>)
        .chain(std::iter::once_with(|| {
            panic!("read past arithmetic failure")
        }));

    let error = execute(commands, &mut store).unwrap_err();

    assert!(matches!(
        &error,
        ExecutorError::Domain {
            client: ClientId(1),
            tx: TransactionId(10),
            source: DomainError::ArithmeticOverflow | DomainError::PrecisionLoss,
        }
    ));
    assert!(error.source().unwrap().is::<DomainError>());
    assert_eq!(store.accounts[&client], original_account);
    assert_eq!(store.transactions[&tx], original_transaction);
    assert_eq!(store.accounts[&ClientId(2)].available.to_string(), "5.0000");
    assert_eq!(store.transactions[&TransactionId(11)].client, ClientId(2));
    assert_eq!(
        *store.calls.borrow(),
        vec![
            Call::Ensure(ClientId(2)),
            Call::Transaction(TransactionId(11)),
            Call::Apply(ClientId(2), TransactionId(11)),
            Call::Ensure(ClientId(1)),
            Call::Transaction(TransactionId(10)),
        ]
    );
}

#[test]
fn empty_input_returns_empty_accounts() {
    let mut store = FakeStore::default();

    assert!(process(Vec::new(), &mut store).is_empty());
    assert_eq!(*store.calls.borrow(), vec![Call::Accounts]);
}
