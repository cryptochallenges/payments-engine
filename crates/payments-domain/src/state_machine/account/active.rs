use super::State;
use crate::state_machine::Outcome;
use crate::state_machine::commands::{Chargeback, Deposit, Dispute, Handler, Resolve, Withdrawal};
use crate::{Account, Command, DomainError, Transaction};

/// An account that accepts payment commands.
pub(crate) struct Active;

impl State for Active {
    /// Selects the handler for the requested command.
    fn apply(
        self,
        account: Account,
        transaction: Option<Transaction>,
        command: Command,
    ) -> Result<Outcome, DomainError> {
        match command {
            Command::Deposit { client, tx, amount } => {
                Deposit { client, tx, amount }.apply(account, transaction)
            }
            Command::Withdrawal { client, tx, amount } => {
                Withdrawal { client, tx, amount }.apply(account, transaction)
            }
            Command::Dispute { client, .. } => Dispute { client }.apply(account, transaction),
            Command::Resolve { client, .. } => Resolve { client }.apply(account, transaction),
            Command::Chargeback { client, .. } => Chargeback { client }.apply(account, transaction),
        }
    }
}
