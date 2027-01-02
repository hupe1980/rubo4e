//! ISO 8601 duration parsing for BO4E's `dauer` fields.
//!
//! `Zeitraum.dauer` is an ISO 8601 string (`"P1DT30H4S"`) that neither serde nor
//! the `time` crate parses, so the field stays a `String` and this reads it.
//!
//! # Years and months are refused, not guessed
//!
//! `P1Y` and `P1M` have no fixed length — a year is 365 or 366 days, a month 28
//! to 31 — so converting either needs a start date the `dauer` does not carry.
//! They return
//! [`CalendarComponent`](crate::iso8601_duration::Iso8601DurationError::CalendarComponent)
//! rather than a
//! nominal average. Weeks and below are exact and parse fine.
//!
//! ```
//! # #[cfg(feature = "time")] {
//! use rubo4e::iso8601_duration::{parse, Iso8601DurationError};
//!
//! // BO4E's own example: 1 day + 30 hours + 4 seconds.
//! use time::Duration;
//! assert_eq!(
//!     parse("P1DT30H4S").unwrap(),
//!     Duration::days(1) + Duration::hours(30) + Duration::seconds(4),
//! );
//! assert_eq!(parse("PT15M").unwrap(), Duration::minutes(15));
//! assert_eq!(parse("P1W").unwrap(), Duration::days(7), "a week is exactly 7 days");
//!
//! // A calendar component has no fixed length, so it is refused.
//! assert_eq!(parse("P1M"), Err(Iso8601DurationError::CalendarComponent { unit: 'M' }));
//! # }
//! ```

use thiserror::Error;

/// Why an ISO 8601 duration string could not be turned into a [`time::Duration`].
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Iso8601DurationError {
    /// The string is not an ISO 8601 duration at all.
    #[error("not an ISO 8601 duration: {reason}")]
    Malformed {
        /// What specifically did not parse.
        reason: &'static str,
    },

    /// The duration carries a years or months component, whose length depends on
    /// when it starts. Resolve it against a concrete date instead.
    #[error(
        "'{unit}' has no fixed length ({}); resolve it against a start date instead",
        if *unit == 'Y' { "a year is 365 or 366 days" } else { "a month is 28 to 31 days" }
    )]
    CalendarComponent {
        /// `'Y'` or `'M'`.
        unit: char,
    },

    /// The value is real but larger than [`time::Duration`] can hold.
    #[error("duration is out of range for time::Duration")]
    OutOfRange,
}

/// Parses an ISO 8601 duration into an exact [`time::Duration`].
///
/// Accepts `[-]P[nW]` and `[-]P[nD][T[nH][nM][nS]]`. A decimal fraction is
/// permitted on the **last** component present (`PT0.5S`, `P1.5D`, `PT1.5H`) and
/// rejected anywhere else (`P1.5DT1H`), as ISO 8601 requires. Both `,` and `.`
/// are accepted as the decimal separator, which ISO 8601 also allows.
///
/// # Errors
///
/// - [`Iso8601DurationError::CalendarComponent`] for `Y` or `M` in the date part
///   with a number other than zero — see the [module docs](self) for why those are refused rather than
///   approximated. Note that `M` *after* the `T` is minutes and parses normally.
/// - [`Iso8601DurationError::Malformed`] for anything that is not a duration.
/// - [`Iso8601DurationError::OutOfRange`] if the value overflows.
pub fn parse(s: &str) -> Result<time::Duration, Iso8601DurationError> {
    let (negative, body) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let body = body
        .strip_prefix('P')
        .ok_or(malformed("must start with 'P'"))?;
    if body.is_empty() {
        return Err(malformed("'P' with no components"));
    }
    let (date, time) = match body.split_once('T') {
        Some((_, "")) => return Err(malformed("'T' with no time components")),
        Some((date, time)) => (date, time),
        None => (body, ""),
    };

    const SECOND: i128 = 1_000_000_000;
    let mut total = Total::default();
    // Largest first, and after the `T` an `M` is minutes.
    total.add(
        date,
        &[
            ('Y', None),
            ('M', None),
            ('W', Some(604_800 * SECOND)),
            ('D', Some(86_400 * SECOND)),
        ],
    )?;
    total.add(
        time,
        &[
            ('H', Some(3_600 * SECOND)),
            ('M', Some(60 * SECOND)),
            ('S', Some(SECOND)),
        ],
    )?;

    let nanos = if negative { -total.nanos } else { total.nanos };
    let seconds = i64::try_from(nanos / SECOND).map_err(|_| Iso8601DurationError::OutOfRange)?;
    // Below a second, so it fits.
    let subsecond = i32::try_from(nanos % SECOND).map_err(|_| Iso8601DurationError::OutOfRange)?;
    Ok(time::Duration::new(seconds, subsecond))
}

const fn malformed(reason: &'static str) -> Iso8601DurationError {
    Iso8601DurationError::Malformed { reason }
}

#[derive(Default)]
struct Total {
    nanos: i128,
    /// ISO 8601 allows a decimal fraction on the last component only.
    fraction_seen: bool,
}

impl Total {
    /// Adds the components of one half. `units` lists the letters allowed there
    /// in the order they must come, each with its length in nanoseconds.
    fn add(
        &mut self,
        mut rest: &str,
        mut units: &[(char, Option<i128>)],
    ) -> Result<(), Iso8601DurationError> {
        while !rest.is_empty() {
            if self.fraction_seen {
                return Err(malformed(
                    "a decimal fraction is only allowed on the last component",
                ));
            }
            let end = rest
                .find(|c: char| c.is_ascii_alphabetic())
                .ok_or(malformed("a value with no unit"))?;
            let (number, tail) = rest.split_at(end);
            let unit = char::from(tail.as_bytes()[0]);
            rest = &tail[1..];

            let at = units
                .iter()
                .position(|(u, _)| *u == unit)
                .ok_or(malformed("an unknown, repeated or misplaced unit"))?;
            let length = match units[at].1 {
                Some(length) => length,
                // No months are no time; any other number of them has no length.
                None if number.bytes().all(|b| matches!(b, b'0' | b'.' | b',')) => 0,
                None => return Err(Iso8601DurationError::CalendarComponent { unit }),
            };
            units = &units[at + 1..];

            self.nanos = scaled(number, length)?
                .checked_add(self.nanos)
                .ok_or(Iso8601DurationError::OutOfRange)?;
            self.fraction_seen = number.contains(['.', ',']);
        }
        Ok(())
    }
}

/// `number` times `length`, cut off below the nanosecond.
fn scaled(number: &str, length: i128) -> Result<i128, Iso8601DurationError> {
    const BAD: Iso8601DurationError = malformed("a component value must be a non-negative number");
    let (whole, fraction) = match number.split_once(['.', ',']) {
        Some((_, "")) => return Err(BAD),
        Some((whole, fraction)) => (whole, fraction),
        None => (number, ""),
    };
    if whole.is_empty() {
        return Err(malformed("a unit with no value"));
    }
    if !whole
        .bytes()
        .chain(fraction.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return Err(BAD);
    }
    let total = whole
        .parse::<i128>()
        .ok()
        .and_then(|n| n.checked_mul(length))
        .ok_or(Iso8601DurationError::OutOfRange)?;
    // A week is 6e14 ns, so 18 digits reach below the nanosecond and fit.
    let (mut digits, mut scale) = (0i128, 1i128);
    for digit in fraction.bytes().take(18) {
        digits = digits * 10 + i128::from(digit - b'0');
        scale *= 10;
    }
    total
        .checked_add(digits * length / scale)
        .ok_or(Iso8601DurationError::OutOfRange)
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::Duration;

    #[test]
    fn parses_the_bo4e_example() {
        // "P1DT30H4S" — the string the schema itself gives for `Zeitraum.dauer`.
        assert_eq!(
            parse("P1DT30H4S"),
            Ok(Duration::days(1) + Duration::hours(30) + Duration::seconds(4))
        );
    }

    #[test]
    fn parses_each_exact_unit() {
        assert_eq!(parse("P3D"), Ok(Duration::days(3)));
        assert_eq!(parse("PT4H"), Ok(Duration::hours(4)));
        assert_eq!(parse("PT15M"), Ok(Duration::minutes(15)));
        assert_eq!(parse("PT30S"), Ok(Duration::seconds(30)));
        assert_eq!(parse("P1W"), Ok(Duration::days(7)));
        assert_eq!(parse("P2W3DT4H5M6S"), Ok(Duration::seconds(1_483_506)));
    }

    /// The one genuinely ambiguous letter: `M` is months before the `T` and
    /// minutes after it.
    #[test]
    fn m_means_months_before_t_and_minutes_after() {
        assert_eq!(
            parse("P1M"),
            Err(Iso8601DurationError::CalendarComponent { unit: 'M' })
        );
        assert_eq!(parse("PT1M"), Ok(Duration::minutes(1)));
        // …and a duration carrying both resolves each in its own half.
        assert_eq!(
            parse("P1MT1M"),
            Err(Iso8601DurationError::CalendarComponent { unit: 'M' })
        );
    }

    #[test]
    fn years_and_months_are_refused_rather_than_approximated() {
        assert_eq!(
            parse("P1Y"),
            Err(Iso8601DurationError::CalendarComponent { unit: 'Y' })
        );
        let err = parse("P1Y").unwrap_err().to_string();
        assert!(err.contains("365 or 366"), "unhelpful message: {err}");
        let err = parse("P2M").unwrap_err().to_string();
        assert!(err.contains("28 to 31"), "unhelpful message: {err}");
    }

    #[test]
    fn accepts_a_decimal_fraction_with_either_separator() {
        assert_eq!(parse("PT0.5S"), Ok(Duration::milliseconds(500)));
        assert_eq!(parse("PT0,5S"), Ok(Duration::milliseconds(500)));
        assert_eq!(parse("PT1.5H"), Ok(Duration::minutes(90)));
    }

    /// Writers that print every component send `P0Y0M0DT15M`.
    #[test]
    fn no_years_and_no_months_are_no_time() {
        assert_eq!(parse("P0Y0M0DT15M"), Ok(Duration::minutes(15)));
        assert_eq!(parse("P0Y"), Ok(Duration::ZERO));
        assert_eq!(
            parse("P0Y1M"),
            Err(Iso8601DurationError::CalendarComponent { unit: 'M' })
        );
    }

    /// A double would give 0.3 s as 300 000 000.000 000 04 ns and lose the last
    /// digits of a long duration.
    #[test]
    fn fractions_are_exact_to_the_nanosecond() {
        assert_eq!(parse("PT0.000000001S"), Ok(Duration::nanoseconds(1)));
        assert_eq!(
            parse("PT9007199254740993.000000001S"),
            Ok(Duration::new(9_007_199_254_740_993, 1))
        );
        assert_eq!(parse("PT0.0000000019S"), Ok(Duration::nanoseconds(1)));
    }

    /// ISO 8601 allows a fraction on the smallest component only. Accepting one
    /// anywhere would make `P1.5DT1H` mean something no other implementation
    /// reads the same way.
    #[test]
    fn a_fraction_is_only_allowed_on_the_last_component() {
        assert_eq!(parse("P1.5D"), Ok(Duration::hours(36)));
        assert_eq!(parse("PT1.5H"), Ok(Duration::minutes(90)));
        assert_eq!(parse("PT1H30.5M"), Ok(Duration::seconds(5430)));
        // …but a fraction on the *only* component is fine, week form included.
        assert_eq!(parse("P1.5W"), Ok(Duration::days(10) + Duration::hours(12)));
        for bad in ["P1.5DT1H", "PT1.5H30M", "PT0.5M1S", "P1.5WT1H"] {
            let err = parse(bad).unwrap_err();
            assert_eq!(
                err,
                Iso8601DurationError::Malformed {
                    reason: "a decimal fraction is only allowed on the last component",
                },
                "{bad:?}"
            );
        }
    }

    #[test]
    fn accepts_a_sign() {
        assert_eq!(parse("-P1D"), Ok(Duration::days(-1)));
        assert_eq!(parse("+P1D"), Ok(Duration::days(1)));
    }

    #[test]
    fn rejects_what_is_not_a_duration() {
        for bad in [
            "",
            "1D",
            "p1d",
            "P",
            "PT",
            "PD",
            "PTS",
            "P1",
            "PT1",
            "P-1D",
            "PXY",
            "P1DX",
            "2026-01-01",
            "PT1H1",
            "P1D1W",
            "P1D2D",
            "PT1S1H",
            "P1H",
            "P1DT",
            "P1ä",
        ] {
            assert!(
                parse(bad).is_err(),
                "{bad:?} must not parse as a duration, got {:?}",
                parse(bad)
            );
        }
    }

    /// A lowercase designator is not ISO 8601, and accepting it silently would
    /// make `p1d` mean something no other implementation reads that way.
    #[test]
    fn is_case_sensitive() {
        assert!(parse("p1dt30h4s").is_err());
        assert!(parse("P1dT30h4s").is_err());
    }

    #[test]
    fn reports_out_of_range_rather_than_saturating() {
        assert_eq!(
            parse("P999999999999999999999D"),
            Err(Iso8601DurationError::OutOfRange)
        );
    }

    /// Every string this accepts must round-trip through `Duration` without
    /// panicking, which is the property the fuzz target relies on.
    #[test]
    fn never_panics_on_arbitrary_input() {
        for s in [
            "P", "PT", "P1DT", "PW", "P,S", "P..1D", "PTT1S", "P1D1", "-", "+P",
        ] {
            let _ = parse(s);
        }
    }
}
