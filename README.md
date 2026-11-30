# Payments engine

The engine reads a CSV of client payments and disputes in file order. It keeps
the ledger in memory and writes one balance row per client, sorted by client ID.

## Build and run

Run these commands from the workspace root.

```sh
cargo build
cargo run -- examples/01-basic.csv > accounts.csv
cargo test --workspace
```

The input header is `type,client,tx,amount`. The output header is
`client,available,held,total,locked`. The output shows balances to four decimal
places.

The [examples directory](examples/README.md) contains inputs and expected outputs
for payment operations, dispute transitions, and commands the engine ignores.

## Crate dependencies

```mermaid
flowchart LR
    cli[payments-cli] --> executor[payments-executor]
    cli --> csv[payments-csv]
    cli --> storage[payments-storage]
    executor --> domain[payments-domain]
    executor --> storage
    csv --> domain
    storage --> domain
```

The storage crate defines `LedgerStore` and implements it with an in-memory
ledger. The executor receives a store through that trait.

## Account state machine

`Account::apply(transaction, command)` applies a command to one account snapshot.
Pattern matching selects the account's `Active` or `Locked` state. Each state
implements a common trait, and `Active` dispatches commands to separate handlers.
The deposit states define which dispute operations they accept.

```mermaid
stateDiagram-v2
    state Account {
        [*] --> Active
        Active --> Locked: chargeback of disputed deposit
    }
    state Deposit {
        [*] --> Posted
        Posted --> Disputed: dispute
        Disputed --> Posted: resolve
        Disputed --> ChargedBack: chargeback
    }
```

An applied command returns the account and transaction snapshots to persist.
An ignored command returns its reason. Arithmetic errors stop the command before
the store receives an update.

The domain's `model/` directory separates amounts, identifiers, accounts,
transactions, commands, and checked arithmetic. State behavior and command
handlers have their own modules under `state_machine/`.

## CSV records

The `csv` crate handles record parsing and encoding. Serde deserializes typed
input records and serializes account records. The CSV record types are separate
from the domain models. `Amount::parse` checks payment precision and positivity
after deserialization.

## Processing rules

- A client's first valid command creates a zero-balance account, even if the
  engine ignores the command.
- A withdrawal uses available funds. The engine ignores withdrawals with
  insufficient funds and deposit or withdrawal commands that reuse a recorded
  transaction ID. Transaction IDs are global.
- Disputes apply only to deposits and hold the full amount even if the client
  has spent it. Available funds can go negative. A chargeback can also make
  the total negative.
- Resolving a dispute returns held funds to available and lets the client
  dispute that deposit again. A chargeback removes that deposit's held funds
  and locks the account. Other holds stay in place, and the engine ignores
  later commands for the locked account.
- The engine ignores references to missing transactions or transactions owned
  by another client. It also ignores commands that the deposit's current
  state disallows.

## Precision and errors

`Amount` uses `rust_decimal` to parse positive decimal strings with up to
four fractional digits. Zero and negative payment amounts are input errors.
Checked addition and subtraction preserve scale four within the 96-bit
coefficient limit.

Libraries define typed errors with `thiserror`. The CLI adds context with
`anyhow`. On error, it reports the cause on standard error and exits with a
nonzero status. Fatal input or arithmetic errors stop processing before any
CSV reaches standard output. A write failure can leave partial CSV output.

## Resource use

Ledger processing takes expected O(N) time for N records, plus O(C log C) to
sort C clients. The ledger retains O(C + T) state for T recorded transactions.
The CSV reader scans the input once and keeps buffer space for the largest
record.

## Documentation

- [Architecture and future improvements](docs/payments-engine-design.md)
- [Conversation log](docs/conversation-log.md)
