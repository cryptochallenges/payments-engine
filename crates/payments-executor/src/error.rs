use payments_domain::{ClientId, DomainError, TransactionId};

/// The input or domain failure that stopped command processing.
#[derive(Debug, thiserror::Error)]
pub enum ExecutorError<E: std::error::Error + 'static> {
    /// The command source failed to produce an input record.
    #[error("input error: {0}")]
    Input(#[source] E),
    /// A command failed while calculating balances or transaction state.
    #[error("domain error for client {}, transaction {}: {source}", .client.0, .tx.0)]
    Domain {
        /// The client who issued the failed command.
        client: ClientId,
        /// The transaction referenced by the failed command.
        tx: TransactionId,
        /// The calculation failure.
        #[source]
        source: DomainError,
    },
}
