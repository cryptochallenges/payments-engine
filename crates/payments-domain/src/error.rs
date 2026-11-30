/// A rejected amount or calculation.
#[derive(Debug, thiserror::Error)]
pub enum DomainError {
    /// The input cannot be parsed as an exact decimal.
    #[error("invalid decimal: {0}")]
    InvalidDecimal(#[from] rust_decimal::Error),
    /// An amount is zero or negative.
    #[error("amount must be positive")]
    InvalidAmount,
    /// An amount has more than four fractional digits.
    #[error("amount must have at most four fractional digits")]
    InvalidPrecision,
    /// A calculation exceeds the decimal range.
    #[error("decimal arithmetic overflow")]
    ArithmeticOverflow,
    /// A decimal cannot retain four fractional digits exactly.
    #[error("decimal cannot retain four fractional digits exactly")]
    PrecisionLoss,
}
