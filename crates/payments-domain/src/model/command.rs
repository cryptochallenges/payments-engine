use super::{Amount, ClientId, TransactionId};

/// A requested account operation from the input.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Credits a new deposit.
    Deposit {
        /// The client receiving the deposit.
        client: ClientId,
        /// The identifier of the new transaction.
        tx: TransactionId,
        /// The positive amount to deposit.
        amount: Amount,
    },
    /// Withdraws available funds.
    Withdrawal {
        /// The client withdrawing funds.
        client: ClientId,
        /// The identifier of the new transaction.
        tx: TransactionId,
        /// The positive amount to withdraw.
        amount: Amount,
    },
    /// Opens a dispute for a deposit.
    Dispute {
        /// The client who owns the deposit.
        client: ClientId,
        /// The identifier of the disputed deposit.
        tx: TransactionId,
    },
    /// Resolves an open dispute.
    Resolve {
        /// The client who owns the deposit.
        client: ClientId,
        /// The identifier of the disputed deposit.
        tx: TransactionId,
    },
    /// Reverses a disputed deposit and locks its account.
    Chargeback {
        /// The client who owns the deposit.
        client: ClientId,
        /// The identifier of the disputed deposit.
        tx: TransactionId,
    },
}

impl Command {
    /// Returns the client who issued the command.
    pub fn client(&self) -> ClientId {
        match self {
            Self::Deposit { client, .. }
            | Self::Withdrawal { client, .. }
            | Self::Dispute { client, .. }
            | Self::Resolve { client, .. }
            | Self::Chargeback { client, .. } => *client,
        }
    }

    /// Returns the transaction referenced by the command.
    pub fn tx(&self) -> TransactionId {
        match self {
            Self::Deposit { tx, .. }
            | Self::Withdrawal { tx, .. }
            | Self::Dispute { tx, .. }
            | Self::Resolve { tx, .. }
            | Self::Chargeback { tx, .. } => *tx,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_accessors_return_each_variants_identifiers() {
        let client = ClientId(42);
        let tx = TransactionId(123);
        let amount = Amount::parse("1.2500").unwrap();
        let commands = [
            Command::Deposit {
                client,
                tx,
                amount: amount.clone(),
            },
            Command::Withdrawal { client, tx, amount },
            Command::Dispute { client, tx },
            Command::Resolve { client, tx },
            Command::Chargeback { client, tx },
        ];

        for command in commands {
            assert_eq!(command.client(), client);
            assert_eq!(command.tx(), tx);
        }
    }
}
