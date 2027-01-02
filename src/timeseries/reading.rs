//! One value over one interval, whichever BO4E type it came from.

use super::{is_usable, resolve, UnplacedReason, Wert};
use crate::current::{
    Energiemenge, Menge, Mengeneinheit, Messart, Messwertstatus, Messwertstatuszusatz, Zeitraum,
    Zeitreihenwert,
};
use crate::identifiers::ObisCode;
use std::ops::Range;
use time::{Duration, OffsetDateTime};

/// One value over one interval, with its unit.
///
/// A `Zeitreihenwert` does not know its unit, and an `Energiemenge` spells the
/// same facts differently. This is the one shape for both:
/// [`intervals`](super::Bo4eTimeSeries::intervals) and [`Energiemenge::interval`]
/// read it, `from_intervals` and [`to_energiemenge`](Self::to_energiemenge) write
/// it back.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct IntervalReading<'a> {
    /// The entry's index in `werte`, or `0`.
    pub index: usize,
    /// The interval, `[start, end)`.
    pub range: Range<OffsetDateTime>,
    /// The value.
    pub wert: Option<Wert>,
    /// Its unit.
    pub einheit: Option<Mengeneinheit>,
    /// Whether it was measured, substituted, or is missing.
    pub status: Option<Messwertstatus>,
    /// The reason for the status.
    pub statuszusatz: Option<Messwertstatuszusatz>,
    /// Whether the value is a mean, a peak, or the state at one instant.
    pub messart: Option<Messart>,
    /// The register it belongs to.
    pub obis_kennzahl: Option<&'a ObisCode>,
}

impl IntervalReading<'static> {
    /// A reading of your own, to build a series from.
    #[must_use]
    pub const fn new(
        range: Range<OffsetDateTime>,
        wert: Option<Wert>,
        einheit: Option<Mengeneinheit>,
    ) -> Self {
        Self {
            index: 0,
            range,
            wert,
            einheit,
            status: None,
            statuszusatz: None,
            messart: None,
            obis_kennzahl: None,
        }
    }
}

impl<'a> IntervalReading<'a> {
    /// Sets the status.
    #[must_use]
    pub fn with_status(mut self, status: Messwertstatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Sets the reason for the status.
    #[must_use]
    pub fn with_statuszusatz(mut self, statuszusatz: Messwertstatuszusatz) -> Self {
        self.statuszusatz = Some(statuszusatz);
        self
    }

    /// Sets how the value was formed.
    #[must_use]
    pub fn with_messart(mut self, messart: Messart) -> Self {
        self.messart = Some(messart);
        self
    }

    /// Sets the register.
    #[must_use]
    pub const fn with_obis(mut self, obis: &'a ObisCode) -> Self {
        self.obis_kennzahl = Some(obis);
        self
    }

    /// The length of the interval.
    #[must_use]
    pub fn duration(&self) -> Duration {
        self.range.end - self.range.start
    }

    /// Whether there is a number and its status allows using it. A reading
    /// without a status is taken at its word.
    #[must_use]
    pub fn is_usable(&self) -> bool {
        is_usable(self.wert.as_ref(), self.status.as_ref())
    }

    fn is_peak(&self) -> bool {
        self.messart == Some(Messart::Maximalwert)
    }

    /// What this reading adds to a total, by the rule of
    /// [`total`](super::Bo4eTimeSeries::total): a quantity such as `KWH` as it
    /// is, a power such as `KW` times the length of the interval.
    ///
    /// `None` when the reading is not [usable](Self::is_usable), is a peak
    /// (`MAXIMALWERT`), has a unit without a total or an interval that does not
    /// end after it starts, or when the result is out of range.
    ///
    /// ```
    /// use rubo4e::{current::Mengeneinheit, timeseries::IntervalReading};
    /// use rust_decimal::Decimal;
    /// use time::{macros::datetime, Duration};
    ///
    /// let start = datetime!(2026-01-01 00:00 +01:00);
    /// let reading = IntervalReading::new(
    ///     start..start + Duration::minutes(15),
    ///     Some(Decimal::from(400)),
    ///     Some(Mengeneinheit::Kw),
    /// );
    /// assert_eq!(reading.quantity(), Some((Decimal::from(100), Mengeneinheit::Kwh)));
    /// ```
    #[cfg(feature = "decimal")]
    #[cfg_attr(docsrs, doc(cfg(feature = "decimal")))]
    #[must_use]
    pub fn quantity(&self) -> Option<(rust_decimal::Decimal, Mengeneinheit)> {
        if self.is_peak() || self.range.is_empty() {
            return None;
        }
        let wert = self.wert.filter(|_| self.is_usable())?;
        let (unit, integrate) = super::total::total_unit(self.einheit.as_ref()?)?;
        if !integrate {
            return Some((wert, unit));
        }
        let quantity = wert
            .checked_mul(crate::units::duration_to_seconds(self.duration())?)?
            .checked_div(crate::units::SECONDS_PER_HOUR)?;
        Some((quantity, unit))
    }

    /// As a `Zeitreihenwert`, which has no place for the unit and the register.
    #[must_use]
    pub fn to_zeitreihenwert(&self) -> Zeitreihenwert {
        Zeitreihenwert {
            wert: self.wert.clone(),
            zeitraum: Some(Zeitraum::from_instants(self.range.start, self.range.end)),
            status: self.status.clone(),
            statuszusatz: self.statuszusatz.clone(),
            ..Default::default()
        }
    }

    /// As an `Energiemenge`.
    ///
    /// `None` when the reading is not [usable](Self::is_usable) or is a peak: an
    /// `Energiemenge` can say neither, so both would turn into a quantity.
    #[must_use]
    pub fn to_energiemenge(&self) -> Option<Energiemenge> {
        (self.is_usable() && !self.is_peak()).then(|| Energiemenge {
            menge: Some(Menge {
                wert: self.wert.clone(),
                einheit: self.einheit.clone(),
                ..Default::default()
            }),
            zeitraum: Some(Zeitraum::from_instants(self.range.start, self.range.end)),
            obis_kennzahl: self.obis_kennzahl.cloned(),
            ..Default::default()
        })
    }
}

impl Energiemenge {
    /// This quantity as an [`IntervalReading`].
    ///
    /// # Errors
    ///
    /// An [`UnplacedReason`] when `zeitraum` does not state two instants.
    pub fn interval(&self) -> Result<IntervalReading<'_>, UnplacedReason> {
        let menge = self.menge.as_ref();
        Ok(IntervalReading {
            index: 0,
            range: resolve(self.zeitraum.as_ref())?,
            wert: menge.and_then(|m| m.wert.clone()),
            einheit: menge.and_then(|m| m.einheit.clone()),
            status: None,
            statuszusatz: None,
            messart: None,
            obis_kennzahl: self.obis_kennzahl.as_ref(),
        })
    }
}

#[cfg(feature = "decimal")]
mod building {
    use super::{IntervalReading, Menge, Mengeneinheit, Messart, ObisCode, Zeitreihenwert};
    use crate::current::{Lastgang, Zeitreihe};

    /// Why readings do not make one series.
    #[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
    #[non_exhaustive]
    pub enum SeriesError {
        /// A reading's unit cannot be converted to that of the first.
        #[error(
            "reading {index} is in {}, the first one in {}",
            name(found),
            name(expected)
        )]
        Unit {
            /// The reading's position.
            index: usize,
            /// Its unit.
            found: Option<Mengeneinheit>,
            /// The unit of the first reading.
            expected: Option<Mengeneinheit>,
        },
        /// A reading belongs to another register than the first.
        #[error("reading {index} belongs to another register than the first one")]
        Register {
            /// The reading's position.
            index: usize,
        },
        /// A reading was formed in another way than the first: a peak among means.
        #[error("reading {index} has another messart than the first one")]
        Messart {
            /// The reading's position.
            index: usize,
        },
        /// The readings are peaks, and a `Lastgang` has no field to say so.
        #[error("the readings are peaks, which a Lastgang cannot state")]
        PeakValues,
        /// A reading's interval does not end after it starts.
        #[error("the interval of reading {index} does not end after it starts")]
        NotForward {
            /// The reading's position.
            index: usize,
        },
        /// A converted value does not fit a `Decimal`.
        #[error("reading {index} is out of range in the unit of the first one")]
        Overflow {
            /// The reading's position.
            index: usize,
        },
    }

    fn name(unit: &Option<Mengeneinheit>) -> &str {
        unit.as_ref().map_or("no unit", Mengeneinheit::as_wire)
    }

    #[derive(Default)]
    struct Series {
        werte: Vec<Zeitreihenwert>,
        einheit: Option<Mengeneinheit>,
        messart: Option<Messart>,
        obis_kennzahl: Option<ObisCode>,
    }

    /// A series states its unit, kind and register once, so all readings have to agree.
    fn collect<'a>(
        readings: impl IntoIterator<Item = IntervalReading<'a>>,
    ) -> Result<Series, SeriesError> {
        let mut readings = readings.into_iter().enumerate().peekable();
        let Some((_, first)) = readings.peek() else {
            return Ok(Series::default());
        };
        let (expected, obis) = (first.einheit.clone(), first.obis_kennzahl);
        let messart = first.messart.clone();
        let mut werte = Vec::with_capacity(readings.size_hint().0);
        for (index, reading) in readings {
            if reading.obis_kennzahl != obis {
                return Err(SeriesError::Register { index });
            }
            if reading.messart != messart {
                return Err(SeriesError::Messart { index });
            }
            if reading.range.is_empty() {
                return Err(SeriesError::NotForward { index });
            }
            let mut value = reading.to_zeitreihenwert();
            if reading.einheit != expected {
                let ratio = reading
                    .einheit
                    .as_ref()
                    .zip(expected.as_ref())
                    .and_then(|(from, to)| from.ratio_to(to));
                let Some((n, d)) = ratio else {
                    return Err(SeriesError::Unit {
                        index,
                        found: reading.einheit,
                        expected,
                    });
                };
                if let Some(wert) = value.wert {
                    let converted = wert.checked_mul(n).and_then(|w| w.checked_div(d));
                    value.wert = Some(converted.ok_or(SeriesError::Overflow { index })?);
                }
            }
            werte.push(value);
        }
        Ok(Series {
            werte,
            einheit: expected,
            messart,
            obis_kennzahl: obis.cloned(),
        })
    }

    impl Zeitreihe {
        /// Builds a `Zeitreihe`, in the unit of the first reading. It has no
        /// field for the register.
        ///
        /// # Errors
        ///
        /// A [`SeriesError`] when the readings do not make one series: units that
        /// do not convert, different registers, peaks among means, or an interval
        /// that does not end after it starts.
        ///
        /// ```
        /// use rubo4e::current::{Mengeneinheit, Zeitreihe};
        /// use rubo4e::timeseries::{Bo4eTimeSeries, IntervalReading};
        /// use rust_decimal::Decimal;
        /// use time::{macros::datetime, Duration};
        ///
        /// let start = datetime!(2026-03-01 00:00 +01:00);
        /// let hours = (0..4).map(|i| {
        ///     let from = start + Duration::hours(i);
        ///     IntervalReading::new(
        ///         from..from + Duration::HOUR,
        ///         Some(Decimal::from(100 + i)),
        ///         Some(Mengeneinheit::Kwh),
        ///     )
        /// });
        /// let zeitreihe = Zeitreihe::from_intervals(hours)?;
        /// assert_eq!(zeitreihe.total(), Ok((Decimal::from(406), Mengeneinheit::Kwh)));
        /// # Ok::<(), rubo4e::timeseries::SeriesError>(())
        /// ```
        pub fn from_intervals<'a>(
            readings: impl IntoIterator<Item = IntervalReading<'a>>,
        ) -> Result<Self, SeriesError> {
            let series = collect(readings)?;
            Ok(Self {
                einheit: series.einheit,
                messart: series.messart,
                werte: Some(series.werte),
                ..Default::default()
            })
        }
    }

    impl Lastgang {
        /// Builds a `Lastgang`, in the unit and for the register of the first
        /// reading. The interval length cannot be told from the readings, because
        /// some may be missing.
        ///
        /// # Errors
        ///
        /// As [`Zeitreihe::from_intervals`], and [`SeriesError::PeakValues`].
        pub fn from_intervals<'a>(
            zeit_intervall_laenge: Menge,
            readings: impl IntoIterator<Item = IntervalReading<'a>>,
        ) -> Result<Self, SeriesError> {
            let series = collect(readings)?;
            if series.messart == Some(Messart::Maximalwert) {
                return Err(SeriesError::PeakValues);
            }
            Ok(Self {
                zeit_intervall_laenge: Some(zeit_intervall_laenge),
                messgroesse: series.einheit,
                obis_kennzahl: series.obis_kennzahl,
                werte: Some(series.werte),
                ..Default::default()
            })
        }
    }
}
#[cfg(feature = "decimal")]
pub use building::SeriesError;
