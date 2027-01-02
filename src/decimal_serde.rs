//! Decimal deserialization for BO4E's two spellings of a number.
//!
//! The standard does not settle which to use, so both are read here:
//!
//! | Producer | `Betrag.wert` on the wire |
//! |---|---|
//! | BO4E-python | `"wert": "119.00"` — pydantic renders `Decimal` as a string |
//! | others | `"wert": 119.00` — a plain JSON number |
//!
//! # Only the string spelling is exact
//!
//! A JSON string is parsed digit by digit: the scale is kept, and up to 28
//! decimal places. Further places are rounded. A value out of range is refused,
//! and so is one that rounding would turn into zero. `"1.5E+3"` and `"1E-7"` are
//! read too, because Python writes large and small decimals that way.
//!
//! A JSON number is read with the precision of a double, about 15 digits, and
//! loses its scale: `119.00` arrives as `119`. Whole numbers are exact up to 64
//! bits. This holds whether or not another crate in the build turns on
//! `serde_json`'s `arbitrary_precision`.
//!
//! Writing always gives a string, as BO4E-python does, also when another crate in
//! the build turns on `rust_decimal`'s `serde-float`. Compare amounts rather than
//! spellings: `119` and `119.00` are equal as `Decimal`.
//!
//! # Without the `decimal` feature
//!
//! The field is a `String` holding the lexical form, so `"119.00"` does keep its
//! scale. Serde's own `String` impl accepts only the string spelling, which is
//! why this module covers that case too.

use std::fmt;
// ─── With `decimal`: rust_decimal::Decimal ───────────────────────────────────

#[cfg(feature = "decimal")]
mod imp {
    use super::fmt;
    use rust_decimal::Decimal;

    pub(super) type Value = Decimal;

    pub(super) struct DecimalVisitor;

    impl<'de> serde::de::Visitor<'de> for DecimalVisitor {
        type Value = Decimal;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a decimal as a JSON string or number")
        }

        /// The exact path: the digits are parsed as digits, so scale is kept and
        /// 28 decimal places survive.
        fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Decimal, E> {
            super::parse(v).map_err(E::custom)
        }

        fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Decimal, E> {
            Ok(Decimal::from(v))
        }

        fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Decimal, E> {
            Ok(Decimal::from(v))
        }

        // Not the `From` impls clippy points at: `Decimal::from(u128::MAX)`
        // **panics** (`rust_decimal` unwraps an internal `Option`), and a
        // deserializer must not panic on a value an untrusted payload can carry.
        // `serde_json` never reaches these — it hands JSON integers to
        // `visit_u64` / `visit_i64` — but another `Deserializer` may.
        #[allow(clippy::unnecessary_fallible_conversions)]
        fn visit_u128<E: serde::de::Error>(self, v: u128) -> Result<Decimal, E> {
            Decimal::try_from(v).map_err(E::custom)
        }

        #[allow(clippy::unnecessary_fallible_conversions)]
        fn visit_i128<E: serde::de::Error>(self, v: i128) -> Result<Decimal, E> {
            Decimal::try_from(v).map_err(E::custom)
        }

        #[cfg(feature = "json")]
        fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
            super::wrapped_number(map, self)
        }

        /// The lossy path. Convert through the shortest `f64` rendering rather
        /// than through the raw binary value: `0.1_f64` is
        /// `0.1000000000000000055511151231` in full, and `"0.1"` is what the
        /// sender meant and what every other implementation shows.
        ///
        /// An integer-valued float never reaches here — `serde_json` hands
        /// those to `visit_u64` / `visit_i64` — so this really is the
        /// fractional case, where the scale was lost.
        fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Decimal, E> {
            super::parse(&v.to_string()).map_err(E::custom)
        }
    }
}

// ─── Without `decimal`: the lexical form, as a String ────────────────────────

#[cfg(not(feature = "decimal"))]
mod imp {
    use super::fmt;

    pub(super) type Value = String;

    pub(super) struct DecimalVisitor;

    impl<'de> serde::de::Visitor<'de> for DecimalVisitor {
        type Value = String;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a decimal as a JSON string or number")
        }

        /// Verbatim: this is the one path that keeps a producer's exact
        /// spelling, trailing zeros included.
        fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<String, E> {
            Ok(v.to_owned())
        }

        fn visit_string<E: serde::de::Error>(self, v: String) -> Result<String, E> {
            Ok(v)
        }

        fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<String, E> {
            Ok(v.to_string())
        }

        fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<String, E> {
            Ok(v.to_string())
        }

        fn visit_u128<E: serde::de::Error>(self, v: u128) -> Result<String, E> {
            Ok(v.to_string())
        }

        fn visit_i128<E: serde::de::Error>(self, v: i128) -> Result<String, E> {
            Ok(v.to_string())
        }

        #[cfg(feature = "json")]
        fn visit_map<A: serde::de::MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
            super::wrapped_number(map, self)
        }

        /// A JSON float is already through `f64` by the time a visitor sees it,
        /// so this cannot recover digits the parser dropped.
        fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<String, E> {
            Ok(v.to_string())
        }
    }
}

use imp::{DecimalVisitor, Value};

/// Parses a decimal the way BO4E writers spell one.
///
/// # Errors
/// For text that is not a decimal, is out of range, or would be rounded to zero.
#[cfg(feature = "decimal")]
fn parse(text: &str) -> Result<rust_decimal::Decimal, String> {
    // `rust_decimal` skips underscores; no other implementation does.
    if text.contains('_') {
        return Err("invalid decimal".to_owned());
    }
    let parsed = if text.contains(['e', 'E']) {
        scientific(text)
    } else {
        text.parse()
    }
    .map_err(|e| format!("invalid decimal: {e}"))?;
    let digits = text.split(['e', 'E']).next().unwrap_or(text);
    if parsed.is_zero() && digits.contains(|c: char| matches!(c, '1'..='9')) {
        return Err("decimal has more than 28 places".to_owned());
    }
    Ok(parsed)
}

/// [`Decimal::from_scientific`](rust_decimal::Decimal::from_scientific), except
/// that places beyond the 28th are rounded instead of refused.
#[cfg(feature = "decimal")]
fn scientific(text: &str) -> Result<rust_decimal::Decimal, rust_decimal::Error> {
    use rust_decimal::Decimal;
    const PLACES: u32 = Decimal::MAX_SCALE;
    let small = || {
        let (mantissa, exponent) = text.split_once(['e', 'E'])?;
        let shift: u32 = exponent.strip_prefix('-')?.parse().ok()?;
        let mut value: Decimal = mantissa.parse().ok()?;
        if value.is_zero() {
            return Some(Decimal::new(
                0,
                value.scale().saturating_add(shift).min(PLACES),
            ));
        }
        value = value.round_dp(PLACES.checked_sub(shift)?);
        value.set_scale(value.scale() + shift).ok()?;
        Some(value)
    };
    small().map_or_else(|| Decimal::from_scientific(text), Ok)
}

/// Undoes the wrapping `serde_json` gives every number when a crate in the build
/// enables `arbitrary_precision`, and cuts it back to what the number would have
/// been without.
#[cfg(feature = "json")]
fn wrapped_number<'de, A: serde::de::MapAccess<'de>>(
    mut map: A,
    visitor: DecimalVisitor,
) -> Result<Value, A::Error> {
    use crate::json::value::{ARBITRARY_PRECISION, NUMBER_KEY};
    use serde::de::{Error as _, Visitor as _};

    if *ARBITRARY_PRECISION && map.next_key::<String>()?.as_deref() == Some(NUMBER_KEY) {
        let digits: String = map.next_value()?;
        if let Ok(v) = digits.parse() {
            return visitor.visit_u64(v);
        } else if let Ok(v) = digits.parse() {
            return visitor.visit_i64(v);
        } else if let Ok(v) = digits.parse() {
            return visitor.visit_f64(v);
        }
    }
    Err(A::Error::invalid_type(serde::de::Unexpected::Map, &visitor))
}

struct OptDecimalVisitor;

impl<'de> serde::de::Visitor<'de> for OptDecimalVisitor {
    type Value = Option<Value>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a decimal as a JSON string or number, or null")
    }

    fn visit_none<E: serde::de::Error>(self) -> Result<Option<Value>, E> {
        Ok(None)
    }
    fn visit_unit<E: serde::de::Error>(self) -> Result<Option<Value>, E> {
        Ok(None)
    }
    fn visit_some<D: serde::Deserializer<'de>>(self, d: D) -> Result<Option<Value>, D::Error> {
        d.deserialize_any(DecimalVisitor).map(Some)
    }
}

/// Serializes an optional decimal field as a JSON string or `null`.
///
/// # Errors
/// Only those of the serializer.
pub fn serialize<S: serde::Serializer>(value: &Option<Value>, s: S) -> Result<S::Ok, S::Error> {
    #[cfg(feature = "decimal")]
    return rust_decimal::serde::str_option::serialize(value, s);
    #[cfg(not(feature = "decimal"))]
    serde::Serialize::serialize(value, s)
}

/// Deserializes an optional decimal field from a JSON string, number, or `null`.
///
/// # Errors
/// Returns an error for any other JSON type.
pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> {
    d.deserialize_option(OptDecimalVisitor)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Holder {
        #[serde(default, deserialize_with = "deserialize")]
        wert: Option<Value>,
    }

    fn read(json: &str) -> Option<Value> {
        serde_json::from_str::<Holder>(json).expect("valid").wert
    }

    #[test]
    fn accepts_both_wire_spellings_and_null() {
        assert!(read(r#"{"wert":"119.00"}"#).is_some());
        assert!(read(r#"{"wert":119.00}"#).is_some());
        assert!(read(r#"{"wert":119}"#).is_some());
        assert!(read(r#"{"wert":null}"#).is_none());
        assert!(read("{}").is_none());
    }

    #[test]
    fn rejects_a_non_numeric_json_type() {
        assert!(serde_json::from_str::<Holder>(r#"{"wert":[1]}"#).is_err());
        assert!(serde_json::from_str::<Holder>(r#"{"wert":true}"#).is_err());
    }

    /// The string spelling is the exact one: it keeps the scale a payment or an
    /// invoice line was written with.
    #[test]
    #[cfg(feature = "decimal")]
    fn a_json_string_keeps_its_scale() {
        assert_eq!(read(r#"{"wert":"119.00"}"#).unwrap().to_string(), "119.00");
        assert_eq!(read(r#"{"wert":"0.0725"}"#).unwrap().to_string(), "0.0725");
    }

    /// Long amounts survive the string path…
    #[test]
    #[cfg(feature = "decimal")]
    fn a_json_string_keeps_precision_f64_would_lose() {
        assert_eq!(
            read(r#"{"wert":"12345678901234567890.12"}"#)
                .unwrap()
                .to_string(),
            "12345678901234567890.12"
        );
    }

    /// …and the number path cannot: `serde_json` rounds to `f64` before this
    /// crate is called. Pinned so the limit stays a documented fact.
    #[test]
    #[cfg(feature = "decimal")]
    fn a_json_number_arrives_at_f64_fidelity() {
        let got = read(r#"{"wert":12345678901234567890.12}"#).unwrap();
        assert_eq!(got.to_string(), "12345678901234567000");
    }

    /// Integer and fractional JSON numbers are both accepted (BO4E.NET writes
    /// numbers).
    #[test]
    fn a_decimal_is_read_from_a_json_number() {
        assert!(read(r#"{"wert":0.5}"#).is_some());
        assert!(read(r#"{"wert":119}"#).is_some());
    }

    /// `0.1` is not exactly representable in `f64`; going through the shortest
    /// rendering yields what the sender wrote instead of its binary expansion.
    #[test]
    #[cfg(feature = "decimal")]
    fn a_fractional_number_uses_the_shortest_rendering() {
        assert_eq!(read(r#"{"wert":0.1}"#).unwrap().to_string(), "0.1");
    }

    /// An integer arrives through `visit_u64` / `visit_i64`, which is exact —
    /// including values `f64` could not have carried.
    #[test]
    #[cfg(feature = "decimal")]
    fn an_integer_is_exact() {
        assert_eq!(read(r#"{"wert":119}"#).unwrap().to_string(), "119");
        assert_eq!(read(r#"{"wert":-42}"#).unwrap().to_string(), "-42");
        assert_eq!(
            read(r#"{"wert":9007199254740993}"#).unwrap().to_string(),
            "9007199254740993",
            "2^53 + 1 must survive: an integer must not go through the f64 path"
        );
    }

    #[test]
    #[cfg(feature = "decimal")]
    fn what_cannot_be_held_is_refused() {
        for bad in [
            "1_000",
            "",
            "1e",
            "99999999999999999999999999999999",
            "0.00000000000000000000000000000001",
            "1e-40",
            "1e99999999999",
            "NaN",
            "1,5",
        ] {
            let json = format!(r#"{{"wert":"{bad}"}}"#);
            assert!(serde_json::from_str::<Holder>(&json).is_err(), "{bad}");
        }
        assert!(serde_json::from_str::<Holder>(r#"{"wert":1e-40}"#).is_err());
        assert_eq!(read(r#"{"wert":"0.000"}"#).unwrap().to_string(), "0.000");
    }

    #[test]
    #[cfg(feature = "decimal")]
    fn scientific_notation_is_read() {
        assert_eq!(read(r#"{"wert":"1.5E+3"}"#).unwrap().to_string(), "1500");
        assert_eq!(read(r#"{"wert":"25e-3"}"#).unwrap().to_string(), "0.025");
        // `str(Decimal(1) / Decimal(3000000))` in Python: 34 places.
        assert_eq!(
            read(r#"{"wert":"3.333333333333333333333333333E-7"}"#)
                .unwrap()
                .to_string(),
            "0.0000003333333333333333333333"
        );
        assert!(read(r#"{"wert":"0E-30"}"#).unwrap().is_zero());
        assert_eq!(read(r#"{"wert":"-1E-28"}"#).unwrap().scale(), 28);
    }

    /// Without `decimal` the lexical form is what is kept — including the scale
    /// the `Decimal` path cannot recover from a number.
    #[test]
    #[cfg(not(feature = "decimal"))]
    fn without_the_feature_the_lexical_form_is_kept() {
        assert_eq!(read(r#"{"wert":"119.00"}"#).unwrap(), "119.00");
        assert_eq!(read(r#"{"wert":119}"#).unwrap(), "119");
    }
}
