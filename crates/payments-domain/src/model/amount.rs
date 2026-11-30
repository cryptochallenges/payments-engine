use crate::{Decimal, DomainError};

/// A positive amount with exactly four fractional digits.
#[derive(Debug, Clone, PartialEq)]
pub struct Amount(Decimal);

impl Amount {
    /// Parses a positive decimal with at most four fractional digits.
    pub fn parse(input: &str) -> Result<Self, DomainError> {
        let mut value = Decimal::from_str_exact(input)?;
        if value <= Decimal::ZERO {
            return Err(DomainError::InvalidAmount);
        }
        if value.scale() > 4 {
            return Err(DomainError::InvalidPrecision);
        }
        value.rescale(4);
        if value.scale() != 4 {
            return Err(DomainError::PrecisionLoss);
        }
        Ok(Self(value))
    }

    /// Returns the amount with four fractional digits.
    pub fn value(&self) -> Decimal {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn amount_preserves_four_decimal_places() {
        let amount = Amount::parse("1.2500").unwrap();

        assert_eq!(amount.value().to_string(), "1.2500");
        assert_eq!(amount.value().scale(), 4);
    }

    #[test]
    fn amount_pads_to_four_decimal_places() {
        assert_eq!(Amount::parse("1.2").unwrap().value().to_string(), "1.2000");
    }

    #[test]
    fn amount_rejects_zero_with_either_sign() {
        for input in ["0", "0.0000", "-0", "-0.0000"] {
            assert!(matches!(
                Amount::parse(input),
                Err(DomainError::InvalidAmount)
            ));
        }
    }

    #[test]
    fn amount_rejects_negative_values() {
        assert!(matches!(
            Amount::parse("-1.2500"),
            Err(DomainError::InvalidAmount)
        ));
    }

    #[test]
    fn amount_retains_the_decimal_parser_error() {
        let error = Amount::parse("invalid").unwrap_err();

        assert!(matches!(error, DomainError::InvalidDecimal(_)));
        assert!(error.source().is_some());
    }

    #[test]
    fn amount_rejects_more_than_four_fractional_digits() {
        for input in ["1.00001", "1.00000"] {
            assert!(matches!(
                Amount::parse(input),
                Err(DomainError::InvalidPrecision)
            ));
        }
    }

    #[test]
    fn amount_accepts_the_largest_value_at_scale_four() {
        let input = "7922816251426433759354395.0335";

        assert_eq!(Amount::parse(input).unwrap().value().to_string(), input);
    }

    #[test]
    fn amount_rejects_values_that_cannot_retain_scale_four() {
        assert!(matches!(
            Amount::parse("79228162514264337593543950335"),
            Err(DomainError::PrecisionLoss)
        ));
    }
}
