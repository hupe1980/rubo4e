//! One number for a whole series, or the reason there is none.

use super::{is_usable, place, Bo4eTimeSeries, UnplacedReason};
use crate::current::{Mengeneinheit, Messart};
use rust_decimal::Decimal;
use std::ops::Range;
use time::OffsetDateTime;

/// Why a series has no total. Names the interval where there is one.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum TotalError {
    /// There are no entries.
    #[error("the series has no entries")]
    Empty,
    /// The period does not end after it starts.
    #[error("the period does not end after it starts")]
    EmptyPeriod,
    /// The series does not say what unit its values are in.
    #[error("the series states no unit")]
    NoUnit,
    /// A unit such as `PROZENT` or `HZ`, which neither adds up nor integrates.
    #[error("values in {0} have no total")]
    UnitWithoutTotal(Mengeneinheit),
    /// The values are peaks (`messart` is `MAXIMALWERT`), not means.
    #[error("the values are peaks, which do not add up")]
    PeakValues,
    /// An entry has no place on the timeline.
    #[error("entry {index} has no place on the timeline: {reason}")]
    Unplaced {
        /// Its index in `werte`.
        index: usize,
        /// What is wrong with its `zeitraum`.
        reason: UnplacedReason,
    },
    /// An entry has no number, or a status such as `FEHLT`.
    #[error("entry {index} ({} to {}) has no usable value", range.start, range.end)]
    Unusable {
        /// Its index in `werte`.
        index: usize,
        /// Its interval.
        range: Range<OffsetDateTime>,
    },
    /// An entry lies partly in the period, and how its value divides is unknown.
    #[error("entry {index} ({} to {}) crosses the edge of the period", range.start, range.end)]
    CrossesPeriod {
        /// Its index in `werte`.
        index: usize,
        /// Its interval.
        range: Range<OffsetDateTime>,
    },
    /// No entry covers this stretch.
    #[error("nothing covers {} to {}", .0.start, .0.end)]
    Missing(Range<OffsetDateTime>),
    /// More than one entry covers this stretch.
    #[error("more than one entry covers {} to {}", .0.start, .0.end)]
    Overlapping(Range<OffsetDateTime>),
    /// The result does not fit a `Decimal`.
    #[error("the total is out of range")]
    Overflow,
}

/// What the values of a unit add up to: the unit of the total, and whether each
/// value has to be multiplied by its interval first.
pub(super) fn total_unit(unit: &Mengeneinheit) -> Option<(Mengeneinheit, bool)> {
    if unit.is_extensive() {
        return Some((unit.clone(), false));
    }
    unit.energy_unit().map(|energy| (energy, true))
}

pub(super) fn total<S: Bo4eTimeSeries + ?Sized>(
    series: &S,
    period: Option<Range<OffsetDateTime>>,
) -> Result<(Decimal, Mengeneinheit), TotalError> {
    if period.as_ref().is_some_and(Range::is_empty) {
        return Err(TotalError::EmptyPeriod);
    }
    if series.messart() == Some(&Messart::Maximalwert) {
        return Err(TotalError::PeakValues);
    }
    let unit = series.einheit().ok_or(TotalError::NoUnit)?;
    let (unit, integrate) =
        total_unit(unit).ok_or_else(|| TotalError::UnitWithoutTotal(unit.clone()))?;

    let werte = series.werte();
    let status = series.default_status();
    let mut sum = Decimal::ZERO;
    let mut ranges = Vec::with_capacity(werte.len());
    for (index, value) in werte.iter().enumerate() {
        let range = place(value).map_err(|reason| TotalError::Unplaced { index, reason })?;
        if let Some(period) = &period {
            if range.end <= period.start || range.start >= period.end {
                continue;
            }
            if range.start < period.start || range.end > period.end {
                return Err(TotalError::CrossesPeriod { index, range });
            }
        }
        let wert = match value.wert {
            Some(wert) if is_usable(Some(&wert), value.status.as_ref().or(status)) => wert,
            _ => return Err(TotalError::Unusable { index, range }),
        };
        let part = if integrate {
            crate::units::duration_to_seconds(range.end - range.start)
                .and_then(|seconds| wert.checked_mul(seconds))
        } else {
            Some(wert)
        };
        sum = part
            .and_then(|part| sum.checked_add(part))
            .ok_or(TotalError::Overflow)?;
        ranges.push(range);
    }

    check_coverage(ranges, period)?;
    if integrate {
        sum = sum
            .checked_div(crate::units::SECONDS_PER_HOUR)
            .ok_or(TotalError::Overflow)?;
    }
    Ok((sum, unit))
}

/// Every instant covered once.
fn check_coverage(
    mut ranges: Vec<Range<OffsetDateTime>>,
    period: Option<Range<OffsetDateTime>>,
) -> Result<(), TotalError> {
    ranges.sort_unstable_by_key(|r| r.start);
    let Some(start) = period
        .as_ref()
        .map(|p| p.start)
        .or_else(|| ranges.first().map(|r| r.start))
    else {
        return Err(TotalError::Empty);
    };
    let mut covered_to = start;
    for r in &ranges {
        if r.start > covered_to {
            return Err(TotalError::Missing(covered_to..r.start));
        }
        if r.start < covered_to {
            return Err(TotalError::Overlapping(r.start..covered_to.min(r.end)));
        }
        covered_to = r.end;
    }
    match period {
        Some(period) if covered_to < period.end => Err(TotalError::Missing(covered_to..period.end)),
        _ => Ok(()),
    }
}
