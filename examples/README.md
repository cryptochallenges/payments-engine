# Payment examples

Run each file as a separate input. The engine starts with an empty ledger for
each invocation.

From the workspace root, build the CLI and run an example:

```sh
cargo build --locked
./target/debug/payments-cli examples/01-basic.csv
```

The output is:

```csv
client,available,held,total,locked
1,9.5000,0.0000,9.5000,false
```

## Inputs and expected outputs

| Input | Behavior | Expected output |
| --- | --- | --- |
| [01-basic.csv](01-basic.csv) | Two deposits and a withdrawal leave 9.5000 available. | [Balances](expected/01-basic.csv) |
| [02-dispute.csv](02-dispute.csv) | A dispute holds the full deposit after part of it has been spent. Available funds become negative. | [Balances](expected/02-dispute.csv) |
| [03-resolve.csv](03-resolve.csv) | Resolving the dispute releases held funds. | [Balances](expected/03-resolve.csv) |
| [04-chargeback.csv](04-chargeback.csv) | A chargeback reverses the held deposit and locks the account. Later payments leave its balances unchanged. | [Balances](expected/04-chargeback.csv) |
| [05-ignored-commands.csv](05-ignored-commands.csv) | Covers insufficient funds, duplicate IDs, another client's deposit, invalid states, and missing transactions. | [Balances](expected/05-ignored-commands.csv) |
| [06-multiple-clients.csv](06-multiple-clients.csv) | One account locks with another deposit still held. Other accounts continue independently, and output is sorted by client ID. | [Balances](expected/06-multiple-clients.csv) |

In example 05, the first withdrawal fails because funds are insufficient.
Its transaction ID remains available for the later withdrawal of 2.0000.
A client's first valid command creates its account, including commands the
engine ignores.

To display all six results:

```sh
for input in examples/0*.csv; do
    printf '\n%s\n' "$input"
    ./target/debug/payments-cli "$input"
done
```

## Invalid precision

```sh
./target/debug/payments-cli examples/errors/invalid-precision.csv
```

The withdrawal on line 3 has five fractional digits. The CLI exits with status 1
and reports `amount must have at most four fractional digits` on standard error.
Standard output remains empty, including the earlier valid deposit.
