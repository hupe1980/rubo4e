//! The arithmetic behind the validators, independent of the schema series.
//!
//! Every amount here came off the wire. `rust_decimal`'s operators panic on
//! overflow, so only `checked_*` is used, and an overflow is a failure.

#[cfg(any(feature = "time", feature = "decimal"))]
use garde::Error;

#[cfg(any(feature = "time", feature = "decimal"))]
type Outcome = Result<(), Error>;

/// For a start or lower bound the schema calls *inklusiv* and an end or upper
/// bound it calls *exklusiv*.
///
/// Equal values describe an empty period (a contract cancelled before it
/// began), which the text does not rule out.
#[cfg(any(feature = "time", feature = "decimal"))]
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

    /// The decimal places of a currency's minor unit, from ISO 4217.
    ///
    /// Without a currency it is the euro's: a wrong guess only makes a rounded
    /// amount in a currency without cents count as exact.
    fn minor_unit(currency: Option<&str>) -> u32 {
        match currency {
            Some(
                "BIF" | "CLP" | "DJF" | "GNF" | "ISK" | "JPY" | "KMF" | "KRW" | "PYG" | "RWF"
                | "UGX" | "UYI" | "VND" | "VUV" | "XAF" | "XOF" | "XPF",
            ) => 0,
            Some("BHD" | "IQD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND") => 3,
            Some("CLF") => 4,
            _ => 2,
        }
    }

    /// Whether `stated` is a correct rounding of `computed`.
    ///
    /// Half a unit in the last stated place, either way: invoices round halves
    /// up, `Decimal::round_dp` rounds them to even, and both are right.
    ///
    /// `places` is the coarsest rounding to expect: for an amount, the minor unit
    /// of its currency. Trailing zeros say nothing: `300.00` arrives as `300` in
    /// a JSON number, and `213.01` as `213.0100` from a database column.
    fn agrees(computed: Decimal, stated: Decimal, places: u32) -> bool {
        let places = stated.normalize().scale().max(places);
        // `try_new`: `Decimal::new` panics on a scale above 28. An amount
        // already at that scale leaves no room for a tolerance.
        let half_ulp = Decimal::try_new(5, places + 1).unwrap_or(Decimal::ZERO);
        computed
            .checked_sub(stated)
            .is_some_and(|d| d.abs() <= half_ulp)
    }

    /// An amount and the code of its currency, as far as the document states them.
    pub(in crate::validation) type Amount<'a> = (Option<Decimal>, Option<&'a str>);

    /// `total` must be the sum of `parts`, in one currency.
    ///
    /// Checked only when the total and every part state an amount: a list that
    /// omits one is incomplete, not wrong.
    pub(in crate::validation) fn check_sum<'a>(
        total_name: &str,
        (total, total_currency): Amount<'a>,
        parts_name: &str,
        parts: impl IntoIterator<Item = Amount<'a>>,
    ) -> Outcome {
        let Some(total) = total else { return Ok(()) };
        let parts: Vec<Amount<'a>> = parts.into_iter().collect();
        let Some(amounts) = parts.iter().map(|p| p.0).collect::<Option<Vec<_>>>() else {
            return Ok(());
        };
        let mut currencies = total_currency
            .into_iter()
            .chain(parts.iter().filter_map(|p| p.1));
        let currency = currencies.next();
        if let (Some(a), Some(b)) = (currency, currencies.find(|c| Some(*c) != currency)) {
            return Err(Error::new(format!(
                "currency mismatch: {total_name} and {parts_name} mix {a} and {b}, \
                 which cannot be summed"
            )));
        }
        check_total(
            total_name,
            total,
            minor_unit(currency),
            parts_name,
            &amounts,
        )
    }

    /// `total` must be the sum of `parts`, which are in its unit. An empty list
    /// states no sum.
    pub(in crate::validation) fn check_total(
        total_name: &str,
        total: Decimal,
        places: u32,
        parts_name: &str,
        parts: &[Decimal],
    ) -> Outcome {
        if parts.is_empty() {
            return Ok(());
        }
        match parts
            .iter()
            .try_fold(Decimal::ZERO, |sum, p| sum.checked_add(*p))
        {
            None => Err(Error::new(format!(
                "{parts_name} overflow the Decimal range when summed"
            ))),
            Some(sum) if !agrees(sum, total, places) => Err(Error::new(format!(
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

    /// `stated` must be the product, rounded as [`agrees`] allows.
    pub(in crate::validation) fn check_product(
        stated_name: &str,
        stated: Decimal,
        currency: Option<&str>,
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
            Some(product) if !agrees(product, stated, minor_unit(currency)) => {
                Err(Error::new(format!(
                    "price ({price}) * quantity ({quantity}) is {} in the unit of {stated_name}, \
                 which does not round to {stated}",
                    product.normalize()
                )))
            }
            Some(_) => Ok(()),
        }
    }
}
