# Payments engine design

## High level architecture

The engine reads CSV commands in file order and writes final account balances. One synchronous executor preserves that order.

| Crate | Responsibility |
| --- | --- |
| `payments-domain` | Domain types, command rules, and pure state transitions. |
| `payments-cli` | Arguments, file access, adapter setup, and exit status. |
| `payments-executor` | Sequential command processing through an injected store. |
| `payments-csv` | Typed CSV records with Serde and supplied I/O handles. |
| `payments-storage` | The `LedgerStore` trait and its in-memory implementation. |

Arrows show Rust crate dependencies.

```mermaid
flowchart LR
    CLI["payments-cli"] --> Executor["payments-executor"]
    CLI --> CSV["payments-csv"]
    CLI --> Storage["payments-storage"]
    Executor --> Domain["payments-domain"]
    CSV --> Domain
    Executor -->|LedgerStore trait| Storage
    Storage --> Domain
    Domain --> Decimal["rust_decimal"]
    CSV --> Serde["serde"]
```

`payments-cli` creates the adapters and injects a command iterator and store into the executor. It passes final account records to the CSV writer.

The executor depends on domain types and the storage crate's trait. The domain receives values through function arguments and has no I/O dependencies.

A Cargo workspace uses `payments-cli` as its default member. The executable accepts one file path from the workspace root:

```sh
cargo run -- transactions.csv > accounts.csv
```

Standard output contains account CSV. Diagnostics use standard error.

## In depth

### Workspace structure

The workspace keeps integration tests with the crate they exercise. Unit tests live in `#[cfg(test)]` modules beside the implementation.

```text
payments/
├── Cargo.toml                       # Workspace; default member: payments-cli
├── Cargo.lock
├── README.md
├── docs/
│   ├── payments-engine-design.md
│   └── conversation-log.md
├── examples/                         # CSV inputs and expected outputs
└── crates/
    ├── payments-domain/
    │   ├── Cargo.toml
    │   ├── src/
    │   │   ├── lib.rs
    │   │   ├── error.rs
    │   │   ├── model/
    │   │   └── state_machine/
    │   └── tests/
    │       └── transitions.rs
    ├── payments-cli/
    │   ├── Cargo.toml
    │   ├── src/
    │   │   └── main.rs
    │   └── tests/
    │       ├── cli.rs
    │       └── fixtures/
    │           ├── transactions.csv
    │           └── accounts.csv
    ├── payments-executor/
    │   ├── Cargo.toml
    │   ├── src/
    │   │   ├── lib.rs
    │   │   └── error.rs
    │   └── tests/
    │       └── processing.rs
    ├── payments-csv/
    │   ├── Cargo.toml
    │   ├── src/
    │   │   ├── lib.rs
    │   │   ├── error.rs
    │   │   ├── reader.rs
    │   │   ├── records/
    │   │   └── writer.rs
    │   └── tests/
    │       └── csv.rs
    └── payments-storage/
        ├── Cargo.toml
        ├── src/
        │   ├── lib.rs
        │   ├── memory.rs
        │   └── store.rs              # LedgerStore trait
        └── tests/
            └── memory.rs
```

Executor tests inject a fake store. CLI tests run the binary against fixtures and compare the account output. `cargo test --workspace` runs all crate tests.

### Core types and transitions

| Type | Contents |
| --- | --- |
| `ClientId`, `TransactionId` | Newtypes around `u16` and `u32`. |
| `Decimal` | Signed balances represented by `rust_decimal::Decimal`. |
| `Amount` | A positive payment amount that wraps `Decimal`. |
| `Account` | Client ID, available funds, held funds, and `Active` or `Locked` status. |
| `Transaction` | Original ID, owner, amount, kind, and dispute state for deposits. |
| `Command` | A deposit, withdrawal, dispute, resolve, or chargeback. |

Domain amount parsing uses `Decimal::from_str_exact` and rejects more than four fractional digits. Balance updates use `checked_add` and `checked_sub`. See the [rust_decimal API](https://docs.rs/rust_decimal/1.43.0/rust_decimal/struct.Decimal.html).

Validate that values and arithmetic results preserve four decimal places exactly within the supported range. Precision loss stops the run. Derive `total` through checked addition before accepting an account update.

`Account::apply(transaction, command)` calculates replacement records from owned snapshots. Pattern matching selects the account state, which dispatches to a command handler. Deposit states control which dispute operations they accept.

Expected business failures return an ignored outcome with a reason. Arithmetic errors stop the run.

The deposit lifecycle follows this diagram. Dispute-related transitions require a matching transaction owner.

```mermaid
stateDiagram-v2
    [*] --> Posted: Accept deposit
    Posted --> Disputed: Dispute
    Disputed --> Posted: Resolve
    Disputed --> ChargedBack: Chargeback
    ChargedBack --> [*]
    note right of ChargedBack
        Lock the account in the same update.
        Locked accounts ignore later commands.
    end note
```

For an active account and an amount `a`, the balance changes are:

| Command | Required condition | Available | Held | Total |
| --- | --- | --- | --- | --- |
| Deposit | Valid amount and unused original ID | `+a` | Unchanged | `+a` |
| Withdrawal | Valid amount, unused ID, and available funds cover `a` | `-a` | Unchanged | `-a` |
| Dispute | Deposit is posted | `-a` | `+a` | Unchanged |
| Resolve | Deposit is disputed | `+a` | `-a` | Unchanged |
| Chargeback | Deposit is disputed | Unchanged | `-a` | `-a` |

Dispute-related commands use the original deposit amount. A chargeback also changes the account to `Locked`.

### Executor and store

`payments-storage` defines the narrow `LedgerStore` trait. Its memory adapter holds accounts by client ID and original transactions by transaction ID.

The executor accepts an iterator of parsed commands. It returns final account records to the CLI after successful processing.

The iterator yields `Result<Command, E>`, so parsing errors propagate without a CSV dependency.

The core defines all balance rules. After a successful transition, the store applies the account and transaction records together. Each update completes before processing continues.

```mermaid
sequenceDiagram
    participant CLI
    participant Executor
    participant Store
    participant Domain
    CLI->>Executor: Execute command iterator with store
    loop Commands in file order
        Executor->>Store: Load account and transaction
        Store-->>Executor: Current records
        Executor->>Domain: Account.apply(transaction, command)
        Domain-->>Executor: Updated records or ignored outcome
        opt Applied
            Executor->>Store: Apply updated records together
        end
    end
    Executor->>Store: Read final accounts
    Store-->>Executor: Accounts
    Executor-->>CLI: Final account records
    CLI->>CLI: Write account CSV
```

Ignored commands leave balances unchanged. Input or arithmetic errors stop processing before account output.

A client's first valid command creates a zero-balance account, including when the payment action is ignored.

Input streams one row at a time. Memory grows with accounts and retained transaction records. Hash maps support sparse transaction IDs.

### CSV

`payments-csv` exposes a command iterator and an account writer. Serde converts typed input and output records. Domain models remain separate from the CSV schema. The CLI supplies the I/O handles.

The reader accepts field whitespace and up to four decimal places. Dispute-related rows accept an empty or omitted trailing amount.

Output uses `client,available,held,total,locked`, with four decimal places. Malformed input and I/O errors produce a diagnostic and a nonzero exit status.

### Error handling

`payments-cli` uses [`anyhow`](https://docs.rs/anyhow/1.0.105/anyhow/) for runtime failures and attaches context with `Context`. Fallible libraries define error enums with [`thiserror`](https://docs.rs/thiserror/2.0.21/thiserror/), preserving underlying causes through `#[source]` or `#[from]`.

| Crate | Error type | Responsibility |
| --- | --- | --- |
| `payments-domain` | `DomainError` | Invalid amounts, arithmetic overflow, or precision loss. |
| `payments-csv` | `CsvError` | CSV parsing and I/O failures, with row information when available. |
| `payments-executor` | `ExecutorError<E>` | Preserve input error `E` or a domain failure, with command context when available. |
| `payments-cli` | `anyhow::Error` | Add file path and operation context for the final diagnostic. |

In-memory storage operations are infallible. Libraries propagate errors to the caller. The CLI prints the error chain once to standard error and exits with a nonzero status.

Input and arithmetic failures stop processing before account output. An output failure can leave partial CSV on standard output.

Expected payment rejections remain ignored outcomes, so processing continues. Tests check typed error variants and verify CLI diagnostics and exit status.

### Assumptions for review

| Ambiguous behavior | Initial choice |
| --- | --- |
| Disputes against withdrawals | Ignore them. Deposits are eligible for dispute. |
| Dispute after funds were spent | Hold the full amount. Available funds can become negative. |
| Commands after an account locks | Ignore them. Existing holds remain. |
| Dispute after resolve | Accept it because the deposit returns to posted. |
| Missing reference, wrong owner, or invalid state | Ignore the command. |
| Duplicate original transaction ID | Ignore the later deposit or withdrawal. |
| Zero or negative payment amount | Treat the row as invalid input. |

### Code practices and checks

Modules have one responsibility. External dependencies enter through constructors or arguments. Enums make command handling exhaustive, and Rust documentation comments explain public APIs.

Core tests cover each transition, ownership checks, and ignored commands. Adapter tests check decimal text and CSV variants. CLI fixtures verify the required interface and final balances.

Checks also cover negative balances after disputes, repeated commands, and arithmetic overflow. Held funds must equal the sum of disputed deposit amounts.

## Future improvements

### Scenario: Kafka input and PostgreSQL storage

A service can process Kafka records continuously and keep account state in PostgreSQL. This moves retained transaction history outside process memory. The example uses one consumer and one partition, processing one record at a time.

| Crate | Change for this scenario |
| --- | --- |
| `payments-domain` | Reuse the existing command rules and transitions. |
| `payments-executor` | Expose `process_one(command, store)`. The CSV batch entry point calls it for each command. |
| `payments-kafka` | Add a runtime that decodes records into commands and injects the PostgreSQL adapter. |
| `payments-postgres` | Implement `payments-storage::LedgerStore` with PostgreSQL transactions. |

Make `LedgerStore` fallible and extend executor errors to preserve storage failures. The memory adapter can use `Infallible` as its error type. The Kafka binary uses `anyhow`. PostgreSQL failures propagate through typed errors derived with `thiserror`.

Arrows show calls and data flow through the proposed components.

```mermaid
flowchart LR
    Kafka["Kafka topic"] --> Runtime["payments-kafka"]
    Runtime --> Executor["payments-executor"]
    Executor --> Domain["payments-domain"]
    Executor -->|LedgerStore| Adapter["payments-postgres"]
    Runtime -->|Begin and commit| Adapter
    Adapter --> Database["PostgreSQL"]
```

### Processing and restart behavior

Disable automatic Kafka offset commits. For each new record, pass a store scoped to one database transaction into the executor:

```mermaid
sequenceDiagram
    participant Kafka
    participant Runtime
    participant Executor
    participant DB as PostgreSQL adapter
    Kafka->>Runtime: Deliver record
    Runtime->>DB: Begin transaction and check record key
    DB-->>Runtime: New record
    Runtime->>Executor: process_one(command, transaction store)
    Executor->>DB: Load records and apply outcome
    Executor-->>Runtime: Applied or ignored
    Runtime->>DB: Save record key and commit
    DB-->>Runtime: Committed
    Runtime->>Kafka: Commit next offset
```

Store a unique `(topic, partition, offset)` key with account and transaction changes in the same [PostgreSQL transaction](https://www.postgresql.org/docs/current/tutorial-transactions.html). Ignored outcomes also record this key.

Kafka can deliver a processed record again after a restart. See [Kafka delivery semantics](https://kafka.apache.org/41/design/design/#message-delivery-semantics). For an existing key, close the database transaction and commit the next Kafka offset without calling the executor.

For example, a deposit of `10.0000` commits to PostgreSQL before the process stops. If its Kafka offset was pending, delivery repeats after restart. The stored key prevents a second credit, so the available balance remains `10.0000`.

On a decoding, domain, or storage failure, stop before advancing the Kafka offset. Roll back any open database transaction. A Kafka commit failure also stops processing. After restart, check the stored key before applying the command.

Integration tests verify that a failed database transaction leaves both the records and key unchanged. Restart tests cover a database commit followed by a failed Kafka offset commit.

Property tests can check balance relationships across generated command sequences. Fuzz tests can exercise malformed CSV input.
