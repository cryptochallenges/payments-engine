use payments_domain::{
    Account, AccountStatus, Amount, ClientId, Command, Decimal, DepositState, DomainError,
    IgnoreReason, Outcome, Transaction, TransactionId, TransactionKind, Updates,
};

const CLIENT: ClientId = ClientId(1);
const TX: TransactionId = TransactionId(1);
const MAXIMUM: &str = "7922816251426433759354395.0335";

fn amount(value: &str) -> Amount {
    Amount::parse(value).unwrap()
}

fn decimal(value: &str) -> Decimal {
    Decimal::from_str_exact(value).unwrap()
}

fn deposit_command(tx: u32, value: &str) -> Command {
    Command::Deposit {
        client: CLIENT,
        tx: TransactionId(tx),
        amount: amount(value),
    }
}

fn withdrawal_command(tx: u32, value: &str) -> Command {
    Command::Withdrawal {
        client: CLIENT,
        tx: TransactionId(tx),
        amount: amount(value),
    }
}

fn deposited() -> Updates {
    applied(Account::new(CLIENT), None, deposit_command(1, "10"))
}

fn spent_deposit() -> Updates {
    let deposit = deposited();
    let withdrawal = applied(deposit.account, None, withdrawal_command(2, "4"));
    Updates {
        account: withdrawal.account,
        transaction: deposit.transaction,
    }
}

fn disputed() -> Updates {
    let spent = spent_deposit();
    applied(
        spent.account,
        Some(spent.transaction),
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
    )
}

fn applied(account: Account, transaction: Option<Transaction>, command: Command) -> Updates {
    match account.apply(transaction, command).unwrap() {
        Outcome::Applied(updates) => updates,
        outcome => panic!("expected applied updates, got {outcome:?}"),
    }
}

fn assert_balances(account: &Account, available: &str, held: &str, total: &str) {
    assert_eq!(account.available.to_string(), available);
    assert_eq!(account.held.to_string(), held);
    assert_eq!(account.total().unwrap().to_string(), total);
    assert_eq!(account.available.scale(), 4);
    assert_eq!(account.held.scale(), 4);
}

fn assert_ignored(
    account: &Account,
    transaction: Option<&Transaction>,
    command: Command,
    reason: IgnoreReason,
) {
    let original_account = account.clone();
    let original_transaction = transaction.cloned();
    assert_eq!(
        account
            .clone()
            .apply(transaction.cloned(), command)
            .unwrap(),
        Outcome::Ignored(reason)
    );
    assert_eq!(account, &original_account);
    assert_eq!(transaction.cloned(), original_transaction);
}

fn assert_arithmetic_error(account: &Account, transaction: Option<&Transaction>, command: Command) {
    let original_account = account.clone();
    let original_transaction = transaction.cloned();
    assert!(matches!(
        account.clone().apply(transaction.cloned(), command),
        Err(DomainError::ArithmeticOverflow | DomainError::PrecisionLoss)
    ));
    assert_eq!(account, &original_account);
    assert_eq!(transaction.cloned(), original_transaction);
}

#[test]
fn deposit_registers_a_posted_transaction() {
    let updates = deposited();

    assert_balances(&updates.account, "10.0000", "0.0000", "10.0000");
    assert_eq!(updates.account.status, AccountStatus::Active);
    assert_eq!(updates.transaction.tx, TX);
    assert_eq!(updates.transaction.client, CLIENT);
    assert_eq!(updates.transaction.amount, amount("10"));
    assert_eq!(
        updates.transaction.kind,
        TransactionKind::Deposit(DepositState::Posted)
    );
}

#[test]
fn withdrawal_debits_available_funds_and_registers_its_amount() {
    let deposit = deposited();
    let updates = applied(deposit.account, None, withdrawal_command(2, "4"));

    assert_balances(&updates.account, "6.0000", "0.0000", "6.0000");
    assert_eq!(updates.transaction.tx, TransactionId(2));
    assert_eq!(updates.transaction.client, CLIENT);
    assert_eq!(updates.transaction.amount, amount("4"));
    assert_eq!(updates.transaction.kind, TransactionKind::Withdrawal);
}

#[test]
fn withdrawal_can_spend_all_available_funds() {
    let updates = applied(deposited().account, None, withdrawal_command(2, "10"));

    assert_balances(&updates.account, "0.0000", "0.0000", "0.0000");
}

#[test]
fn insufficient_available_funds_ignore_a_withdrawal() {
    assert_ignored(
        &deposited().account,
        None,
        withdrawal_command(2, "10.0001"),
        IgnoreReason::InsufficientFunds,
    );
}

#[test]
fn disputed_funds_do_not_pay_for_withdrawals() {
    let updates = disputed();
    assert_ignored(
        &updates.account,
        None,
        withdrawal_command(3, "1"),
        IgnoreReason::InsufficientFunds,
    );
}

#[test]
fn dispute_holds_the_original_deposit_after_funds_were_spent() {
    let updates = disputed();

    assert_balances(&updates.account, "-4.0000", "10.0000", "6.0000");
    assert_eq!(
        updates.transaction.kind,
        TransactionKind::Deposit(DepositState::Disputed)
    );
    assert_eq!(updates.transaction.amount, amount("10"));
}

#[test]
fn resolve_restores_spent_deposit_funds_to_available() {
    let dispute = disputed();
    let updates = applied(
        dispute.account,
        Some(dispute.transaction),
        Command::Resolve {
            client: CLIENT,
            tx: TX,
        },
    );

    assert_balances(&updates.account, "6.0000", "0.0000", "6.0000");
    assert_eq!(
        updates.transaction.kind,
        TransactionKind::Deposit(DepositState::Posted)
    );
}

#[test]
fn resolved_deposit_can_be_disputed_again_and_charged_back() {
    let dispute = disputed();
    let resolved = applied(
        dispute.account,
        Some(dispute.transaction),
        Command::Resolve {
            client: CLIENT,
            tx: TX,
        },
    );
    let redisputed = applied(
        resolved.account,
        Some(resolved.transaction),
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
    );
    let charged_back = applied(
        redisputed.account,
        Some(redisputed.transaction),
        Command::Chargeback {
            client: CLIENT,
            tx: TX,
        },
    );

    assert_balances(&charged_back.account, "-4.0000", "0.0000", "-4.0000");
    assert_eq!(charged_back.account.status, AccountStatus::Locked);
    assert_eq!(
        charged_back.transaction.kind,
        TransactionKind::Deposit(DepositState::ChargedBack)
    );
    assert_ignored(
        &charged_back.account,
        Some(&charged_back.transaction),
        Command::Chargeback {
            client: CLIENT,
            tx: TX,
        },
        IgnoreReason::LockedAccount,
    );
}

#[test]
fn locked_accounts_ignore_every_command_before_other_checks() {
    let mut account = Account::new(CLIENT);
    account.status = AccountStatus::Locked;
    for command in [
        deposit_command(1, "1"),
        withdrawal_command(1, "1"),
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
        Command::Resolve {
            client: CLIENT,
            tx: TX,
        },
        Command::Chargeback {
            client: CLIENT,
            tx: TX,
        },
    ] {
        assert_ignored(&account, None, command, IgnoreReason::LockedAccount);
    }
}

#[test]
fn posted_deposits_ignore_resolve_and_chargeback() {
    let updates = deposited();
    for command in [
        Command::Resolve {
            client: CLIENT,
            tx: TX,
        },
        Command::Chargeback {
            client: CLIENT,
            tx: TX,
        },
    ] {
        assert_ignored(
            &updates.account,
            Some(&updates.transaction),
            command,
            IgnoreReason::InvalidState,
        );
    }
}

#[test]
fn repeated_dispute_does_not_hold_funds_twice() {
    let updates = disputed();
    assert_ignored(
        &updates.account,
        Some(&updates.transaction),
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
        IgnoreReason::InvalidState,
    );
}

#[test]
fn charged_back_deposits_ignore_reference_commands_on_an_active_snapshot() {
    let mut updates = deposited();
    updates.transaction.kind = TransactionKind::Deposit(DepositState::ChargedBack);
    for command in [
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
        Command::Resolve {
            client: CLIENT,
            tx: TX,
        },
        Command::Chargeback {
            client: CLIENT,
            tx: TX,
        },
    ] {
        assert_ignored(
            &updates.account,
            Some(&updates.transaction),
            command,
            IgnoreReason::InvalidState,
        );
    }
}

#[test]
fn missing_reference_transactions_are_ignored() {
    for command in [
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
        Command::Resolve {
            client: CLIENT,
            tx: TX,
        },
        Command::Chargeback {
            client: CLIENT,
            tx: TX,
        },
    ] {
        assert_ignored(
            &Account::new(CLIENT),
            None,
            command,
            IgnoreReason::MissingTransaction,
        );
    }
}

#[test]
fn references_to_another_clients_transaction_are_ignored() {
    let updates = deposited();
    let other = ClientId(2);
    for command in [
        Command::Dispute {
            client: other,
            tx: TX,
        },
        Command::Resolve {
            client: other,
            tx: TX,
        },
        Command::Chargeback {
            client: other,
            tx: TX,
        },
    ] {
        assert_ignored(
            &Account::new(other),
            Some(&updates.transaction),
            command,
            IgnoreReason::WrongOwner,
        );
    }
}

#[test]
fn withdrawals_cannot_be_disputed_resolved_or_charged_back() {
    let updates = applied(deposited().account, None, withdrawal_command(2, "4"));
    for command in [
        Command::Dispute {
            client: CLIENT,
            tx: TransactionId(2),
        },
        Command::Resolve {
            client: CLIENT,
            tx: TransactionId(2),
        },
        Command::Chargeback {
            client: CLIENT,
            tx: TransactionId(2),
        },
    ] {
        assert_ignored(
            &updates.account,
            Some(&updates.transaction),
            command,
            IgnoreReason::IneligibleTransaction,
        );
    }
}

#[test]
fn existing_original_ids_are_ignored_for_both_original_commands() {
    let updates = deposited();
    for command in [deposit_command(1, "1"), withdrawal_command(1, "1")] {
        assert_ignored(
            &updates.account,
            Some(&updates.transaction),
            command,
            IgnoreReason::DuplicateTransaction,
        );
    }
}

#[test]
fn original_ids_cannot_be_reused_by_another_client() {
    let updates = deposited();
    let other = ClientId(2);
    for command in [
        Command::Deposit {
            client: other,
            tx: TX,
            amount: amount("1"),
        },
        Command::Withdrawal {
            client: other,
            tx: TX,
            amount: amount("1"),
        },
    ] {
        assert_ignored(
            &Account::new(other),
            Some(&updates.transaction),
            command,
            IgnoreReason::DuplicateTransaction,
        );
    }
}

#[test]
fn deposit_rejects_arithmetic_errors_without_changing_original_snapshots() {
    let mut updates = deposited();
    updates.account.available = decimal(MAXIMUM);
    assert_arithmetic_error(&updates.account, None, deposit_command(2, "0.0001"));
}

#[test]
fn deposit_rejects_an_unrepresentable_total_after_valid_balance_arithmetic() {
    let mut account = Account::new(CLIENT);
    account.held = decimal(MAXIMUM);
    assert_arithmetic_error(&account, None, deposit_command(1, "0.0001"));
}

#[test]
fn withdrawal_checks_the_resulting_total() {
    let mut account = Account::new(CLIENT);
    account.available = decimal("1.0000");
    account.held = decimal(MAXIMUM);
    assert_arithmetic_error(&account, None, withdrawal_command(1, "0.5000"));
}

#[test]
fn dispute_rejects_subtraction_errors_without_changing_original_snapshots() {
    let mut updates = deposited();
    updates.account.available = -decimal(MAXIMUM);
    assert_arithmetic_error(
        &updates.account,
        Some(&updates.transaction),
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
    );
}

#[test]
fn dispute_rejects_held_overflow_after_valid_available_subtraction() {
    let mut updates = deposited();
    updates.account.held = decimal(MAXIMUM);
    assert_arithmetic_error(
        &updates.account,
        Some(&updates.transaction),
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
    );
}

#[test]
fn resolve_rejects_available_overflow_after_valid_held_subtraction() {
    let mut updates = disputed();
    updates.account.available = decimal(MAXIMUM);
    assert_arithmetic_error(
        &updates.account,
        Some(&updates.transaction),
        Command::Resolve {
            client: CLIENT,
            tx: TX,
        },
    );
}

#[test]
fn chargeback_rejects_held_subtraction_errors_without_locking_the_source() {
    let mut updates = disputed();
    updates.account.held = -decimal(MAXIMUM);
    assert_arithmetic_error(
        &updates.account,
        Some(&updates.transaction),
        Command::Chargeback {
            client: CLIENT,
            tx: TX,
        },
    );
}

#[test]
fn held_matches_the_sum_of_multiple_disputed_deposits() {
    let first = deposited();
    let second = applied(first.account, None, deposit_command(2, "7"));
    let first_dispute = applied(
        second.account,
        Some(first.transaction),
        Command::Dispute {
            client: CLIENT,
            tx: TX,
        },
    );
    let second_dispute = applied(
        first_dispute.account,
        Some(second.transaction),
        Command::Dispute {
            client: CLIENT,
            tx: TransactionId(2),
        },
    );
    assert_balances(&second_dispute.account, "0.0000", "17.0000", "17.0000");
    assert_eq!(
        second_dispute.account.held,
        first_dispute.transaction.amount.value() + second_dispute.transaction.amount.value()
    );
    let resolved = applied(
        second_dispute.account,
        Some(first_dispute.transaction),
        Command::Resolve {
            client: CLIENT,
            tx: TX,
        },
    );
    assert_balances(&resolved.account, "10.0000", "7.0000", "17.0000");
    assert_eq!(
        resolved.account.held,
        second_dispute.transaction.amount.value()
    );
}

#[test]
fn chargeback_locks_only_the_account_that_owns_the_disputed_deposit() {
    let first = disputed();
    let other = ClientId(2);
    let second = applied(
        Account::new(other),
        None,
        Command::Deposit {
            client: other,
            tx: TransactionId(3),
            amount: amount("7"),
        },
    );
    let charged_back = applied(
        first.account,
        Some(first.transaction),
        Command::Chargeback {
            client: CLIENT,
            tx: TX,
        },
    );
    let withdrawn = applied(
        second.account,
        None,
        Command::Withdrawal {
            client: other,
            tx: TransactionId(4),
            amount: amount("2"),
        },
    );

    assert_eq!(charged_back.account.status, AccountStatus::Locked);
    assert_eq!(withdrawn.account.client, other);
    assert_eq!(withdrawn.account.status, AccountStatus::Active);
    assert_balances(&withdrawn.account, "5.0000", "0.0000", "5.0000");
}
