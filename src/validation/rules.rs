//! The arithmetic behind the validators, independent of the schema series.
//!
//! Every amount here came off the wire. `rust_decimal`'s operators panic on
//! overflow, so only `checked_*` is used, and an overflow is a failure.

#[cfg(any(feature = "time", feature = "decimal"))]
use garde::Error;

#[cfg(any(feature = "time", feature = "decimal"))]
type Outcome = Result<(), Error>;

/// For a start the schema calls *inklusiv* and an end it calls *exklusiv*.
///
/// Equal values describe an empty period (a contract cancelled before it
/// began), which the text does not rule out.
#[cfg(feature = "time")]
pub(super) fn check_order<T: PartialOrd + std::fmt::Display>(
    (start_name, start): (&str, Option<T>),
    (end_name, end): (&str, Option<T>),
) -> Outcome {
    match (start, end) {
        (Some(start), Some(end)) if start > end => Err(Error::new(format!(
            "{start_name} ({start}) must not be after {end_name} ({end})"
        ))),
        _ => Ok(()),
    }
}

#[cfg(feature = "decimal")]
pub(super) use amounts::*;

#[cfg(feature = "decimal")]
mod amounts {
    use super::{Error, Outcome};
    use rust_decimal::Decimal;

    /// Whether `stated` is a correct rounding of `computed` to its own scale.
    ///
    /// Half a unit in the last stated place, either way: invoices round halves
    /// up, `Decimal::round_dp` rounds them to even, and both are right.
    fn agrees(computed: Decimal, stated: Decimal) -> bool {
        // `try_new`: `Decimal::new` panics on a scale above 28. An amount
        // already at that scale leaves no room for a tolerance.
        let half_ulp = Decimal::try_new(5, stated.scale() + 1).unwrap_or(Decimal::ZERO);
        computed
            .checked_sub(stated)
            .is_some_and(|d| d.abs() <= half_ulp)
    }

    /// An amount and its currency, as far as the document states them.
    pub(in crate::validation) type Amount<C> = (Option<Decimal>, Option<C>);

    /// `total` must be the sum of `parts`.
    ///
    /// Checked only when the total and every part state an amount: a list that
    /// omits one is incomplete, not wrong.
    pub(in crate::validation) fn check_sum<C: Copy + PartialEq + std::fmt::Debug>(
        total_name: &str,
        (total, total_currency): Amount<C>,
        parts_name: &str,
        parts: impl IntoIterator<Item = Amount<C>>,
    ) -> Outcome {
        let Some(total) = total else { return Ok(()) };
        let mut sum = Some(Decimal::ZERO);
        let mut currency = total_currency;
        let mut mismatch = None;
        let mut any = false;
        for (amount, part_currency) in parts {
            let Some(amount) = amount else { return Ok(()) };
            any = true;
            sum = sum.and_then(|s| s.checked_add(amount));
            match (currency, part_currency) {
                (Some(a), Some(b)) if a != b => mismatch = mismatch.or(Some((a, b))),
                (None, b) => currency = b,
                _ => {}
            }
        }
        if !any {
            return Ok(());
        }
        if let Some((a, b)) = mismatch {
            return Err(Error::new(format!(
                "currency mismatch: {total_name} and {parts_name} mix {a:?} and {b:?}, \
                 which cannot be summed"
            )));
        }
        match sum {
            None => Err(Error::new(format!(
                "{parts_name} overflow the Decimal range when summed"
            ))),
            Some(sum) if !agrees(sum, total) => Err(Error::new(format!(
                "{parts_name} sum to {sum}, but {total_name} is {total}"
            ))),
            Some(_) => Ok(()),
        }
    }

    /// `price * quantity`, with what the units contribute: the product is
    /// multiplied by `numerator` and divided by `denominator`.
    pub(in crate::validation) struct Product {
        pub price: Decimal,
        pub quantity: Decimal,
        pub numerator: Decimal,
        pub denominator: Decimal,
    }

    /// `stated` must be the product, rounded to its own scale.
    pub(in crate::validation) fn check_product(
        stated_name: &str,
        stated: Decimal,
        p: &Product,
    ) -> Outcome {
        // Multiply first, divide once: a pre-rounded factor would drift.
        let product = p
            .price
            .checked_mul(p.quantity)
            .and_then(|v| v.checked_mul(p.numerator))
            .and_then(|v| v.checked_div(p.denominator));
        let (price, quantity) = (p.price, p.quantity);
        match product {
            None => Err(Error::new(format!(
                "price ({price}) * quantity ({quantity}) overflows the Decimal range"
            ))),
            Some(product) if !agrees(product, stated) => Err(Error::new(format!(
                "price ({price}) * quantity ({quantity}) is {} in the unit of {stated_name}, \
                 which does not round to {stated}",
                product.normalize()
            ))),
            Some(_) => Ok(()),
        }
    }
}
