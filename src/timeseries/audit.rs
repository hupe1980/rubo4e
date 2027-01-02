//! What is there, what is missing, what is doubled.

use super::{german_time, is_usable, place, Bo4eTimeSeries, UnplacedReason};
use std::ops::Range;
use time::{Date, Duration, OffsetDateTime, PrimitiveDateTime};

/// How long an interval is meant to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum IntervalLength {
    /// A fixed length, such as a quarter of an hour.
    Exact(Duration),
    /// Calendar days. A day on which the clock changes has 23 or 25 hours.
    Days(u32),
    /// Calendar months.
    Months(u32),
}

impl IntervalLength {
    /// Reads a `Menge` such as `15 MINUTE`, `1 TAG` or `1 MONAT`.
    ///
    /// `None` when it is not a positive length of time, or a fraction of a month.
    #[cfg(feature = "decimal")]
    #[cfg_attr(docsrs, doc(cfg(feature = "decimal")))]
    #[must_use]
    pub fn from_menge(menge: &crate::current::Menge) -> Option<Self> {
        use crate::current::Mengeneinheit as E;
        use rust_decimal::prelude::ToPrimitive as _;

        let wert = menge
            .wert
            .filter(|w| w.is_sign_positive() && !w.is_zero())?;
        let times = |n: u32| {
            let whole = wert.is_integer().then(|| wert.to_u32())??;
            whole.checked_mul(n)
        };
        let calendar = match menge.einheit.as_ref()? {
            E::Tag => times(1).map(Self::Days),
            E::Woche => times(7).map(Self::Days),
            E::Monat => times(1).map(Self::Months),
            E::Quartal => times(3).map(Self::Months),
            E::Halbjahr => times(6).map(Self::Months),
            E::Jahr => times(12).map(Self::Months),
            _ => None,
        };
        calendar.or_else(|| menge.as_duration().map(Self::Exact))
    }

    /// Whether `range` has this length.
    ///
    /// Days and months are counted on the clock, in German legal time or in the
    /// offsets `range` itself is written with.
    #[must_use]
    pub fn matches(self, range: &Range<OffsetDateTime>) -> bool {
        let on_clock = |step: &dyn Fn(Date) -> Option<Date>| {
            let written = |at: OffsetDateTime| Some(PrimitiveDateTime::new(at.date(), at.time()));
            [german_time::local, written].iter().any(|clock| {
                let (Some(start), Some(end)) = (clock(range.start), clock(range.end)) else {
                    return false;
                };
                start.time() == end.time() && step(start.date()) == Some(end.date())
            })
        };
        match self {
            Self::Exact(length) => range.end - range.start == length,
            Self::Days(n) => on_clock(&|d| d.checked_add(Duration::days(i64::from(n)))),
            Self::Months(n) => on_clock(&|d| add_months(d, n)),
        }
    }
}

/// The same day `n` months on, or the last day of a shorter month.
fn add_months(date: Date, n: u32) -> Option<Date> {
    let months = i64::from(date.year()) * 12 + i64::from(u8::from(date.month())) - 1 + i64::from(n);
    let year = i32::try_from(months.div_euclid(12)).ok()?;
    let month = time::Month::try_from(u8::try_from(months.rem_euclid(12) + 1).ok()?).ok()?;
    let day = date.day().min(month.length(year));
    Date::from_calendar_date(year, month, day).ok()
}

/// An entry without a place on the timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct UnplacedValue {
    /// Its index in `werte`.
    pub index: usize,
    /// What is wrong with its `zeitraum`.
    pub reason: UnplacedReason,
}

/// What [`audit`](Bo4eTimeSeries::audit) found.
///
/// These are facts, not errors: whether a gap matters is for you to say.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct CoverageReport {
    /// The period checked: the one given, or the span of the entries. `None`
    /// when no entry has a place on the timeline.
    pub period: Option<Range<OffsetDateTime>>,
    /// The time covered, counting an overlap once.
    pub covered: Duration,
    /// Stretches no entry covers, in order.
    pub gaps: Vec<Range<OffsetDateTime>>,
    /// Stretches more than one entry covers, in order.
    pub overlaps: Vec<Range<OffsetDateTime>>,
    /// Entries without a place on the timeline.
    pub unplaced: Vec<UnplacedValue>,
    /// Indices of entries that do not have the
    /// [`interval_length`](Bo4eTimeSeries::interval_length) the series states.
    pub wrong_length: Vec<usize>,
    /// Indices of entries without a usable value: no number, or a status such as
    /// `FEHLT` or `NICHT_VERWENDBAR`.
    pub unusable: Vec<usize>,
    /// Whether an entry starts before the one listed ahead of it.
    pub out_of_order: bool,
}

impl CoverageReport {
    /// Whether the entries cover the period exactly once, each with the length
    /// the series states. Says nothing about the values; see
    /// [`is_usable`](Self::is_usable). A period that does not end after it starts
    /// is never complete.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.period.as_ref().is_some_and(|p| !p.is_empty())
            && self.gaps.is_empty()
            && self.overlaps.is_empty()
            && self.unplaced.is_empty()
            && self.wrong_length.is_empty()
    }

    /// Whether the series is [complete](Self::is_complete) and every value can be
    /// used. Substitute and forecast values count as usable.
    #[must_use]
    pub fn is_usable(&self) -> bool {
        self.is_complete() && self.unusable.is_empty()
    }

    /// The covered share of the period, from `0.0` to `1.0`.
    #[must_use]
    pub fn coverage_ratio(&self) -> Option<f64> {
        let period = self.period.as_ref()?;
        let length = period.end - period.start;
        length
            .is_positive()
            .then(|| self.covered.as_seconds_f64() / length.as_seconds_f64())
    }

    /// The time no entry covers.
    #[must_use]
    pub fn missing(&self) -> Duration {
        self.gaps
            .iter()
            .fold(Duration::ZERO, |sum, g| sum.saturating_add(g.end - g.start))
    }
}

pub(super) fn audit<S: Bo4eTimeSeries + ?Sized>(
    series: &S,
    period: Option<Range<OffsetDateTime>>,
) -> CoverageReport {
    let mut report = CoverageReport::default();
    let werte = series.werte();
    let (length, status) = (series.interval_length(), series.default_status());

    let mut ranges = Vec::with_capacity(werte.len());
    for (index, value) in werte.iter().enumerate() {
        let range = match place(value) {
            Ok(range) => range,
            Err(reason) => {
                report.unplaced.push(UnplacedValue { index, reason });
                continue;
            }
        };
        report.out_of_order |= ranges
            .last()
            .is_some_and(|previous: &Range<_>| range.start < previous.start);
        let inside = period
            .as_ref()
            .is_none_or(|p| range.start < p.end && range.end > p.start);
        if inside {
            if !is_usable(value.wert.as_ref(), value.status.as_ref().or(status)) {
                report.unusable.push(index);
            }
            if length.is_some_and(|length| !length.matches(&range)) {
                report.wrong_length.push(index);
            }
        }
        ranges.push(range);
    }

    let Some(period) = period.or_else(|| span(&ranges)) else {
        return report;
    };
    ranges.retain(|r| r.start < period.end && r.end > period.start);
    ranges.sort_unstable_by_key(|r| (r.start, r.end));

    let mut covered_to = period.start;
    for r in &ranges {
        let (start, end) = (r.start.max(period.start), r.end.min(period.end));
        if start > covered_to {
            report.gaps.push(covered_to..start);
        } else if start < covered_to {
            add_overlap(&mut report.overlaps, start..covered_to.min(end));
        }
        if end > covered_to {
            report.covered = report.covered.saturating_add(end - start.max(covered_to));
            covered_to = end;
        }
    }
    if covered_to < period.end {
        report.gaps.push(covered_to..period.end);
    }
    report.period = Some(period);
    report
}

fn span(ranges: &[Range<OffsetDateTime>]) -> Option<Range<OffsetDateTime>> {
    let start = ranges.iter().map(|r| r.start).min()?;
    let end = ranges.iter().map(|r| r.end).max()?;
    Some(start..end)
}

/// Adds an overlap, joining it to the last one where they touch. They come
/// sorted by start.
fn add_overlap(overlaps: &mut Vec<Range<OffsetDateTime>>, new: Range<OffsetDateTime>) {
    match overlaps.last_mut() {
        Some(last) if new.start <= last.end => last.end = last.end.max(new.end),
        _ => overlaps.push(new),
    }
}
