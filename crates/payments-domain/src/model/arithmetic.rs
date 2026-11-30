use crate::{Decimal, DomainError};

/// Adds balances at scale four without rounding.
pub(crate) fn checked_add(left: Decimal, right: Decimal) -> Result<Decimal, DomainError> {
    if left.scale() != 4 || right.scale() != 4 {
        return Err(DomainError::PrecisionLoss);
    }
    exact_result(left.checked_add(right))
}

/// Subtracts balances at scale four without rounding.
pub(crate) fn checked_sub(left: Decimal, right: Decimal) -> Result<Decimal, DomainError> {
    if left.scale() != 4 || right.scale() != 4 {
        return Err(DomainError::PrecisionLoss);
    }
    exact_result(left.checked_sub(right))
}

/// Rejects rounded results and restores scale four for an exact zero.
fn exact_result(result: Option<Decimal>) -> Result<Decimal, DomainError> {
    let mut value = result.ok_or(DomainError::ArithmeticOverflow)?;
    if value.is_zero() {
        value.rescale(4);
    } else if value.scale() < 4 {
        return Err(DomainError::PrecisionLoss);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Amount;

    #[test]
    fn checked_add_rejects_precision_loss_at_the_positive_boundary() {
        let maximum = Amount::parse("7922816251426433759354395.0335")
            .unwrap()
            .value();
        let increment = Amount::parse("0.0001").unwrap().value();

        assert!(matches!(
            checked_add(maximum, increment),
            Err(DomainError::ArithmeticOverflow | DomainError::PrecisionLoss)
        ));
    }

    #[test]
    fn checked_sub_rejects_precision_loss_at_the_negative_boundary() {
        let maximum = Amount::parse("7922816251426433759354395.0335")
            .unwrap()
            .value();
        let increment = Amount::parse("0.0001").unwrap().value();

        assert!(matches!(
            checked_sub(-maximum, increment),
            Err(DomainError::ArithmeticOverflow | DomainError::PrecisionLoss)
        ));
    }

    #[test]
    fn checked_arithmetic_keeps_zero_at_scale_four() {
        let amount = Amount::parse("1.2500").unwrap().value();

        for result in [checked_sub(amount, amount), checked_add(amount, -amount)] {
            let zero = result.unwrap();
            assert!(zero.is_zero());
            assert_eq!(zero.scale(), 4);
        }
    }

    #[test]
    fn checked_arithmetic_requires_operands_at_scale_four() {
        let amount = Amount::parse("1.2500").unwrap().value();

        assert!(matches!(
            checked_add(amount, Decimal::ONE),
            Err(DomainError::PrecisionLoss)
        ));
        assert!(matches!(
            checked_sub(Decimal::ONE, amount),
            Err(DomainError::PrecisionLoss)
        ));
    }
}
