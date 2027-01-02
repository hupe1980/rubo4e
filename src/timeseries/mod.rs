//! Placing a BO4E time series on a timeline, checking it, and totalling it.
//!
//! BO4E carries readings over time in two shapes:
//!
//! | Shape | Carried by | Each entry is | Read with |
//! |---|---|---|---|
//! | **Interval series** | [`Lastgang`], [`Zeitreihe`] | a value **over** a `Zeitraum` | [`Bo4eTimeSeries`] |
//! | **Register** | [`Zaehlwerk`](crate::current::Zaehlwerk) | the meter's state **at** an instant | `Zaehlwerk::consumption` |
//!
//! # Interval series
//!
//! Nothing in the schema requires the entries to be sorted, contiguous, disjoint,
//! or as long as the `Lastgang` says. [`audit`](Bo4eTimeSeries::audit) reports
//! which of these hold. `total` gives the energy, or an error naming the interval
//! that makes the total incomplete.
//!
//! ```
//! # #[cfg(feature = "decimal")] {
//! use rubo4e::current::{Lastgang, Menge, Mengeneinheit, Zeitraum, Zeitreihenwert};
//! use rubo4e::timeseries::{Bo4eTimeSeries, TotalError};
//! use rust_decimal::Decimal;
//! use time::{macros::datetime, Duration, OffsetDateTime};
//!
//! fn quarter_hour(from: OffsetDateTime, kw: i64) -> Zeitreihenwert {
//!     Zeitreihenwert {
//!         wert: Some(Decimal::from(kw)),
//!         zeitraum: Some(Zeitraum::from_instants(from, from + Duration::minutes(15))),
//!         ..Default::default()
//!     }
//! }
//!
//! let start = datetime!(2026-01-01 00:00 +01:00);
//! let mut lastgang = Lastgang {
//!     messgroesse: Some(Mengeneinheit::Kw),
//!     zeit_intervall_laenge: Some(Menge {
//!         wert: Some(Decimal::ONE),
//!         einheit: Some(Mengeneinheit::ViertelStunde),
//!         ..Default::default()
//!     }),
//!     werte: Some(vec![
//!         quarter_hour(start, 400),
//!         quarter_hour(start + Duration::minutes(30), 480),
//!     ]),
//!     ..Default::default()
//! };
//!
//! // The quarter-hour in the middle is missing.
//! let hole = start + Duration::minutes(15)..start + Duration::minutes(30);
//! assert_eq!(lastgang.audit().gaps, [hole.clone()]);
//! assert_eq!(lastgang.total(), Err(TotalError::Missing(hole)));
//!
//! // 400, 440 and 480 kW for a quarter of an hour each.
//! let werte = lastgang.werte.as_mut().unwrap();
//! werte.push(quarter_hour(start + Duration::minutes(15), 440));
//! assert_eq!(lastgang.total(), Ok((Decimal::from(330), Mengeneinheit::Kwh)));
//! # }
//! ```
//!
//! A series cannot tell that its last day is missing. When you know the period,
//! pass it to [`audit_over`](Bo4eTimeSeries::audit_over) or `total_over`;
//! [`german_midnight`] and [`gas_day_start`] give its ends.
//!
//! None of this is part of `.validate()`: BO4E allows a series with gaps.

// A reading's number is `Copy` with the `decimal` feature and a `String` without.
#![cfg_attr(feature = "decimal", allow(clippy::clone_on_copy))]

use crate::convenience::ZeitpunktError;
use crate::current::{Lastgang, Mengeneinheit, Messart, Messwertstatus, Zeitreihe, Zeitreihenwert};
use crate::identifiers::ObisCode;
use std::ops::Range;
use time::OffsetDateTime;

mod audit;
mod german_time;
mod reading;
#[cfg(feature = "decimal")]
mod register;
#[cfg(feature = "decimal")]
mod total;

pub use audit::{CoverageReport, IntervalLength, UnplacedValue};
pub use german_time::{gas_day_start, german_midnight};
pub use reading::IntervalReading;
#[cfg(feature = "decimal")]
#[cfg_attr(docsrs, doc(cfg(feature = "decimal")))]
pub use reading::SeriesError;
#[cfg(feature = "decimal")]
#[cfg_attr(docsrs, doc(cfg(feature = "decimal")))]
pub use register::{Consumption, ConsumptionError, RegisterReading};
#[cfg(feature = "decimal")]
#[cfg_attr(docsrs, doc(cfg(feature = "decimal")))]
pub use total::TotalError;

/// A reading's number: `Decimal`, or the text without the `decimal` feature.
#[cfg(feature = "decimal")]
type Wert = rust_decimal::Decimal;
#[cfg(not(feature = "decimal"))]
type Wert = String;

/// A series of values over intervals: [`Lastgang`] and [`Zeitreihe`].
///
/// Your own type needs [`werte`](Self::werte) and [`einheit`](Self::einheit); the
/// rest follows.
pub trait Bo4eTimeSeries {
    /// The entries, or an empty slice when there are none.
    fn werte(&self) -> &[Zeitreihenwert];

    /// The unit all values are in.
    fn einheit(&self) -> Option<&Mengeneinheit>;

    /// The length every entry is meant to have, when the series states one.
    fn interval_length(&self) -> Option<IntervalLength> {
        None
    }

    /// How the values were formed: mean, peak, or instantaneous.
    fn messart(&self) -> Option<&Messart> {
        None
    }

    /// The status of every entry that states none of its own.
    fn default_status(&self) -> Option<&Messwertstatus> {
        None
    }

    /// The register the values come from.
    fn obis_kennzahl(&self) -> Option<&ObisCode> {
        None
    }

    /// The entries as [`IntervalReading`]s, in the order they are listed.
    ///
    /// Entries without a readable interval are left out;
    /// [`audit`](Self::audit) lists them.
    fn intervals(&self) -> impl Iterator<Item = IntervalReading<'_>> {
        let (einheit, status) = (self.einheit(), self.default_status());
        let (messart, obis_kennzahl) = (self.messart(), self.obis_kennzahl());
        self.werte()
            .iter()
            .enumerate()
            .filter_map(move |(index, value)| {
                Some(IntervalReading {
                    index,
                    range: place(value).ok()?,
                    wert: value.wert.clone(),
                    einheit: einheit.cloned(),
                    status: value.status.as_ref().or(status).cloned(),
                    statuszusatz: value.statuszusatz.clone(),
                    messart: messart.cloned(),
                    obis_kennzahl,
                })
            })
    }

    /// Checks the series against the span of its own entries.
    fn audit(&self) -> CoverageReport {
        audit::audit(self, None)
    }

    /// Checks the series against the period `[start, end)` it was meant to cover.
    ///
    /// Entries outside the period are ignored, and those crossing its edge are
    /// cut to it.
    fn audit_over(&self, period: Range<OffsetDateTime>) -> CoverageReport {
        audit::audit(self, Some(period))
    }

    /// The total over the span of the series' own entries, and its unit.
    ///
    /// Quantities such as `KWH` or `KUBIKMETER` are added. Powers such as `KW`
    /// are integrated over each interval, giving the matching energy unit, and
    /// rounded once at the end.
    ///
    /// # Errors
    ///
    /// The total is complete or it is a [`TotalError`]: one missing, unusable or
    /// doubled interval makes it wrong. To total what there is, add up the
    /// [`quantity`](IntervalReading::quantity) of the [`intervals`](Self::intervals)
    /// you accept.
    #[cfg(feature = "decimal")]
    #[cfg_attr(docsrs, doc(cfg(feature = "decimal")))]
    fn total(&self) -> Result<(rust_decimal::Decimal, Mengeneinheit), TotalError> {
        total::total(self, None)
    }

    /// The total over the period `[start, end)`, which the series must cover.
    ///
    /// Use this for billing: [`total`](Self::total) cannot know that the last day
    /// is missing. Entries outside the period are ignored.
    ///
    /// # Errors
    ///
    /// As [`total`](Self::total), and [`TotalError::CrossesPeriod`] for an entry
    /// that lies partly in the period.
    ///
    /// ```
    /// use rubo4e::timeseries::{german_midnight, Bo4eTimeSeries, TotalError};
    /// use time::macros::date;
    ///
    /// let march = german_midnight(date!(2026 - 03 - 01))..german_midnight(date!(2026 - 04 - 01));
    /// let lastgang = rubo4e::current::Lastgang {
    ///     messgroesse: Some(rubo4e::current::Mengeneinheit::Kw),
    ///     ..Default::default()
    /// };
    /// assert_eq!(lastgang.total_over(march.clone()), Err(TotalError::Missing(march)));
    /// ```
    #[cfg(feature = "decimal")]
    #[cfg_attr(docsrs, doc(cfg(feature = "decimal")))]
    fn total_over(
        &self,
        period: Range<OffsetDateTime>,
    ) -> Result<(rust_decimal::Decimal, Mengeneinheit), TotalError> {
        total::total(self, Some(period))
    }
}

impl Bo4eTimeSeries for Lastgang {
    fn werte(&self) -> &[Zeitreihenwert] {
        self.werte.as_deref().unwrap_or_default()
    }

    /// From `messgroesse`, which for a `Lastgang` is a unit.
    fn einheit(&self) -> Option<&Mengeneinheit> {
        self.messgroesse.as_ref()
    }

    /// From `zeitIntervallLaenge`. `None` without the `decimal` feature.
    fn interval_length(&self) -> Option<IntervalLength> {
        #[cfg(feature = "decimal")]
        return IntervalLength::from_menge(self.zeit_intervall_laenge.as_ref()?);
        #[cfg(not(feature = "decimal"))]
        None
    }

    fn obis_kennzahl(&self) -> Option<&ObisCode> {
        self.obis_kennzahl.as_ref()
    }
}

impl Bo4eTimeSeries for Zeitreihe {
    fn werte(&self) -> &[Zeitreihenwert] {
        self.werte.as_deref().unwrap_or_default()
    }

    fn einheit(&self) -> Option<&Mengeneinheit> {
        self.einheit.as_ref()
    }

    fn messart(&self) -> Option<&Messart> {
        self.messart.as_ref()
    }

    /// From `wertherkunft`.
    fn default_status(&self) -> Option<&Messwertstatus> {
        self.wertherkunft.as_ref()
    }
}

/// Why an entry has no place on the timeline.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum UnplacedReason {
    /// There is no `zeitraum`.
    #[error("no zeitraum")]
    MissingZeitraum,
    /// One end lacks the date or the time of day.
    #[error("the zeitraum does not state a date and a time of day at both ends")]
    NotAnInstantRange,
    /// One end is there but cannot be read.
    #[error(transparent)]
    Malformed(#[from] ZeitpunktError),
    /// The interval ends where it starts, or before.
    #[error("the interval does not end after it starts")]
    NotForward,
}

/// Resolves a `Zeitraum` to a non-empty half-open interval.
fn resolve(
    zeitraum: Option<&crate::current::Zeitraum>,
) -> Result<Range<OffsetDateTime>, UnplacedReason> {
    let range = zeitraum
        .ok_or(UnplacedReason::MissingZeitraum)?
        .as_instant_range()
        .ok_or(UnplacedReason::NotAnInstantRange)??;
    if range.is_empty() {
        return Err(UnplacedReason::NotForward);
    }
    Ok(range)
}

fn place(value: &Zeitreihenwert) -> Result<Range<OffsetDateTime>, UnplacedReason> {
    resolve(value.zeitraum.as_ref())
}

/// Whether there is a number and its status does not rule it out.
fn is_usable(wert: Option<&Wert>, status: Option<&Messwertstatus>) -> bool {
    wert.is_some() && status.is_none_or(Messwertstatus::is_usable)
}
