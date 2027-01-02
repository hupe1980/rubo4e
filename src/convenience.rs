//! Methods written by hand on the generated BO4E types.

/// Reads the number out of an optional amount, quantity or price.
///
/// ```
/// # #[cfg(feature = "decimal")] {
/// use rubo4e::prelude::*;
/// use rubo4e::current::{Betrag, Rechnung};
/// use rust_decimal::Decimal;
///
/// let rechnung = Rechnung {
///     gesamtnetto: Some(Betrag { wert: Some(Decimal::from(100)), ..Default::default() }),
///     ..Default::default()
/// };
/// assert_eq!(rechnung.gesamtnetto.wert(), Some(Decimal::from(100)));
/// assert_eq!(rechnung.gesamtbrutto.wert(), None);
/// # }
/// ```
#[cfg(feature = "decimal")]
#[cfg_attr(docsrs, doc(cfg(feature = "decimal")))]
pub trait WertExt {
    /// `None` when the field or its `wert` is absent.
    fn wert(&self) -> Option<rust_decimal::Decimal>;
}

#[cfg(feature = "decimal")]
macro_rules! wert_ext {
    ($($name:ident),*) => {$(
        impl WertExt for Option<crate::current::$name> {
            fn wert(&self) -> Option<rust_decimal::Decimal> {
                self.as_ref()?.wert
            }
        }
    )*};
}
#[cfg(feature = "decimal")]
wert_ext!(Betrag, Menge, Preis);

/// What the `format: "time"` accessors return: a time of day plus the UTC offset
/// it was written with, or the reason it did not parse.
///
/// The offset is `Option` because BO4E does not require one — see
/// [`offset_time`](crate::offset_time).
#[cfg(all(feature = "versioned", feature = "time"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "versioned", feature = "time"))))]
pub type OffsetTimeResult =
    Result<(time::Time, Option<time::UtcOffset>), crate::offset_time::OffsetTimeError>;

// ── Zeitraum ─────────────────────────────────────────────────────────────────

#[cfg(all(feature = "versioned", feature = "time"))]
mod zeitraum_impl {
    use super::{OffsetTimeResult, ZeitpunktError};
    use crate::current::Zeitraum;
    use std::ops::{Range, RangeInclusive};
    use time::{Date, OffsetDateTime};

    /// # Boundary conventions
    ///
    /// BO4E states these on the fields themselves, and they are not the same for
    /// all three pairs:
    ///
    /// | Pair | Type | Interval | Read by |
    /// |---|---|---|---|
    /// | `startdatum` / `enddatum` | `time::Date` | `[start, end]` — **closed** | [`as_inclusive_range`](Zeitraum::as_inclusive_range) |
    /// | `startuhrzeit` / `enduhrzeit` | time of day + offset | `[start, end)` — **half-open** | [`startuhrzeit_parsed`](Zeitraum::startuhrzeit_parsed) |
    /// | all four together | `time::OffsetDateTime` | `[start, end)` — **half-open** | [`as_instant_range`](Zeitraum::as_instant_range) |
    /// | `dauer` | ISO 8601 duration | — | [`dauer_parsed`](Zeitraum::dauer_parsed) |
    ///
    /// So `2026-01-01 … 2026-01-31` is all 31 days of January, and
    /// `startdatum == enddatum` is one day.
    ///
    /// The date accessors read the date pair only: for a quarter-hour,
    /// [`whole_days`](Zeitraum::whole_days) is `Some(1)`. Tell the two apart with
    /// [`is_instant_range`](Zeitraum::is_instant_range).
    impl Zeitraum {
        /// Returns the period as an inclusive range, when **both** dates are present.
        ///
        /// The end date belongs to the period. [`bounds`](Self::bounds) also
        /// returns a period with an open end, and
        /// [`as_instant_range`](Self::as_instant_range) reads one with times.
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::date;
        ///
        /// let january = Zeitraum {
        ///     startdatum: Some(date!(2026-01-01)),
        ///     enddatum: Some(date!(2026-01-31)),
        ///     ..Default::default()
        /// };
        /// let range = january.as_inclusive_range().expect("both dates present");
        /// assert!(range.contains(&date!(2026-01-31)), "the end date is inside");
        /// # }
        /// ```
        #[must_use]
        pub fn as_inclusive_range(&self) -> Option<RangeInclusive<Date>> {
            Some(self.startdatum?..=self.enddatum?)
        }

        /// Returns both boundary dates as they stand, either of which may be absent.
        ///
        /// An absent boundary is an **open end**, not a missing value: no
        /// `startdatum` means "since forever", no `enddatum` means "until further
        /// notice". [`contains`](Self::contains) reads them the same way.
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::date;
        ///
        /// let ongoing = Zeitraum {
        ///     startdatum: Some(date!(2026-01-01)),
        ///     ..Default::default()
        /// };
        /// match ongoing.bounds() {
        ///     (Some(start), Some(end)) => println!("{start} through {end} inclusive"),
        ///     (Some(start), None)      => println!("{start} onwards"),
        ///     (None, Some(end))        => println!("until {end} inclusive"),
        ///     (None, None)             => println!("unbounded"),
        /// }
        /// # }
        /// ```
        #[must_use]
        pub fn bounds(&self) -> (Option<Date>, Option<Date>) {
            (self.startdatum, self.enddatum)
        }

        /// Returns `true` if `date` falls in `[startdatum, enddatum]` — **both
        /// boundaries included**.
        ///
        /// An absent boundary is unbounded on that side, so a
        /// default-constructed `Zeitraum` answers `true` to everything. Filter on
        /// [`as_inclusive_range`](Self::as_inclusive_range) where a period must
        /// actually be stated.
        ///
        /// Reads the **date pair only**, so a value carrying a time of day
        /// contains the whole day either boundary falls in. Use
        /// [`contains_instant`](Self::contains_instant) for those.
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::date;
        ///
        /// let january = Zeitraum {
        ///     startdatum: Some(date!(2026-01-01)),
        ///     enddatum: Some(date!(2026-01-31)),
        ///     ..Default::default()
        /// };
        /// assert!(january.contains(date!(2026-01-01)));   // start: inside
        /// assert!(january.contains(date!(2026-01-31)));   // end:   inside
        /// assert!(!january.contains(date!(2026-02-01)));
        ///
        /// // A single-day period is `start == end`, exactly as BO4E's own
        /// // examples show.
        /// let one_day = Zeitraum {
        ///     startdatum: Some(date!(2026-03-15)),
        ///     enddatum: Some(date!(2026-03-15)),
        ///     ..Default::default()
        /// };
        /// assert!(one_day.contains(date!(2026-03-15)));
        /// assert_eq!(one_day.whole_days(), Some(1));
        /// # }
        /// ```
        #[must_use]
        pub fn contains(&self, date: Date) -> bool {
            let start_ok = self.startdatum.is_none_or(|d| date >= d);
            let end_ok = self.enddatum.is_none_or(|d| date <= d);
            start_ok && end_ok
        }

        /// Returns the number of days the period covers, when both dates are present.
        ///
        /// Both boundaries count, so January 2026 (`2026-01-01` … `2026-01-31`)
        /// is 31 days and a one-day period is 1.
        ///
        /// Returns `None` if either bound is absent, and `0` for a reversed pair
        /// (which [`validate_zeitraum`] rejects).
        ///
        /// Counts **calendar days**, from the date pair alone: a 15-minute slot
        /// inside one day is `Some(1)`, not a fraction.
        /// [`instant_duration`](Self::instant_duration) measures such a value.
        ///
        /// [`validate_zeitraum`]: crate::validation::current::validate_zeitraum
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::date;
        ///
        /// let january = Zeitraum {
        ///     startdatum: Some(date!(2026-01-01)),
        ///     enddatum: Some(date!(2026-01-31)),
        ///     ..Default::default()
        /// };
        /// assert_eq!(january.whole_days(), Some(31));
        /// # }
        /// ```
        #[must_use]
        pub fn whole_days(&self) -> Option<i64> {
            let (start, end) = (self.startdatum?, self.enddatum?);
            Some(((end - start).whole_days() + 1).max(0))
        }

        /// Parses `dauer` as an exact [`time::Duration`].
        ///
        /// BO4E stores it as an ISO 8601 duration string (`"P1DT30H4S"`), which
        /// neither `serde` nor `time` parses.
        ///
        /// Returns `None` when `dauer` is absent, so a missing value and an
        /// unparsable one stay distinguishable.
        ///
        /// # Errors
        ///
        /// [`Iso8601DurationError`](crate::iso8601_duration::Iso8601DurationError)
        /// — including for a `P1Y` / `P1M` whose length depends on when it
        /// starts, which is refused rather than approximated. See the
        /// [module docs](crate::iso8601_duration).
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        ///
        /// use time::Duration;
        ///
        /// let z = Zeitraum { dauer: Some("P1DT30H4S".into()), ..Default::default() };
        /// assert_eq!(
        ///     z.dauer_parsed(),
        ///     Some(Ok(Duration::days(1) + Duration::hours(30) + Duration::seconds(4))),
        /// );
        ///
        /// assert_eq!(Zeitraum::default().dauer_parsed(), None);
        /// # }
        /// ```
        #[must_use]
        pub fn dauer_parsed(
            &self,
        ) -> Option<Result<time::Duration, crate::iso8601_duration::Iso8601DurationError>> {
            Some(crate::iso8601_duration::parse(self.dauer.as_deref()?))
        }

        /// Parses `startuhrzeit` into a time of day and its UTC offset.
        ///
        /// Returns `None` when the field is absent. The offset is itself
        /// optional — BO4E does not require one, and a missing offset means
        /// "local time, zone not stated", which is not the same claim as UTC.
        ///
        /// Unlike the date pair, `startuhrzeit` is inclusive and `enduhrzeit`
        /// **exclusive**: the window is `[start, end)`. See the
        /// [boundary conventions](#boundary-conventions).
        ///
        /// # Errors
        ///
        /// [`OffsetTimeError`](crate::offset_time::OffsetTimeError).
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::{offset, time};
        ///
        /// let z = Zeitraum {
        ///     startuhrzeit: Some("18:00:00+01:00".into()),
        ///     enduhrzeit: Some("19:00:00+01:00".into()),
        ///     ..Default::default()
        /// };
        /// assert_eq!(z.startuhrzeit_parsed(), Some(Ok((time!(18:00:00), Some(offset!(+1))))));
        /// assert_eq!(z.enduhrzeit_parsed(),   Some(Ok((time!(19:00:00), Some(offset!(+1))))));
        /// # }
        /// ```
        #[must_use]
        pub fn startuhrzeit_parsed(&self) -> Option<OffsetTimeResult> {
            Some(crate::offset_time::parse(self.startuhrzeit.as_deref()?))
        }

        /// Parses `enduhrzeit` into a time of day and its UTC offset.
        ///
        /// The end of a time window is **exclusive**, the opposite of
        /// `enddatum` on the same type. See
        /// [`startuhrzeit_parsed`](Self::startuhrzeit_parsed).
        ///
        /// # Errors
        ///
        /// [`OffsetTimeError`](crate::offset_time::OffsetTimeError).
        #[must_use]
        pub fn enduhrzeit_parsed(&self) -> Option<OffsetTimeResult> {
            Some(crate::offset_time::parse(self.enduhrzeit.as_deref()?))
        }

        /// Resolves `startdatum` **and** `startuhrzeit` into one instant.
        ///
        /// BO4E's third `Zeitraum` mode, and the one every quarter-hourly
        /// [`Zeitreihenwert`] uses. It needs both halves: a date alone is a whole
        /// day and a time of day alone is a daily recurring window, so either on
        /// its own answers `None`.
        ///
        /// [`Zeitreihenwert`]: crate::current::Zeitreihenwert
        ///
        /// # Errors
        ///
        /// [`ZeitpunktError::Time`] when `startuhrzeit` does not parse, and
        /// [`ZeitpunktError::MissingOffset`] when it carries no UTC offset —
        /// without one there is a wall-clock reading, not an instant.
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::{date, datetime};
        ///
        /// let slot = Zeitraum {
        ///     startdatum: Some(date!(2026-01-01)),
        ///     startuhrzeit: Some("00:00:00+01:00".into()),
        ///     enddatum: Some(date!(2026-01-01)),
        ///     enduhrzeit: Some("00:15:00+01:00".into()),
        ///     ..Default::default()
        /// };
        /// assert_eq!(slot.start_instant(), Some(Ok(datetime!(2026-01-01 00:00 +01:00))));
        ///
        /// // A date without a time of day is a day, not an instant.
        /// let day = Zeitraum { startdatum: Some(date!(2026-01-01)), ..Default::default() };
        /// assert_eq!(day.start_instant(), None);
        /// # }
        /// ```
        #[must_use]
        pub fn start_instant(&self) -> Option<Result<OffsetDateTime, ZeitpunktError>> {
            Some(combine(self.startdatum?, self.startuhrzeit.as_deref()?))
        }

        /// Resolves `enddatum` **and** `enduhrzeit` into one instant.
        ///
        /// The counterpart of [`start_instant`](Self::start_instant). BO4E
        /// declares `enduhrzeit` **exclusive**, so this is the instant the period
        /// stops rather than its last moment — see
        /// [`as_instant_range`](Self::as_instant_range).
        ///
        /// # Errors
        ///
        /// As [`start_instant`](Self::start_instant).
        #[must_use]
        pub fn end_instant(&self) -> Option<Result<OffsetDateTime, ZeitpunktError>> {
            Some(combine(self.enddatum?, self.enduhrzeit.as_deref()?))
        }

        /// Returns the period as a **half-open** instant range, `[start, end)`.
        ///
        /// `Range`, not `RangeInclusive`: `startuhrzeit` is *"inklusiv"* and
        /// `enduhrzeit` *"exklusiv"*, the opposite of the date pair on the same
        /// struct. Consecutive quarter-hours therefore abut without overlapping.
        ///
        /// `None` unless all four fields are present —
        /// [`is_instant_range`](Self::is_instant_range) tells the two shapes
        /// apart.
        ///
        /// # Errors
        ///
        /// As [`start_instant`](Self::start_instant), reporting whichever end
        /// failed first.
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::datetime;
        ///
        /// let slot = Zeitraum::from_instants(
        ///     datetime!(2026-01-01 00:00 +01:00),
        ///     datetime!(2026-01-01 00:15 +01:00),
        /// );
        /// let range = slot.as_instant_range().unwrap().unwrap();
        /// assert!(range.contains(&datetime!(2026-01-01 00:00 +01:00)));   // start: inside
        /// assert!(!range.contains(&datetime!(2026-01-01 00:15 +01:00)));  // end:   outside
        /// # }
        /// ```
        #[must_use]
        pub fn as_instant_range(&self) -> Option<Result<Range<OffsetDateTime>, ZeitpunktError>> {
            let start = self.start_instant()?;
            let end = self.end_instant()?;
            Some(match (start, end) {
                (Err(e), _) | (Ok(_), Err(e)) => Err(e),
                (Ok(s), Ok(e)) => Ok(s..e),
            })
        }

        /// Whether this `Zeitraum` states a full instant on **both** ends — the
        /// shape [`as_instant_range`](Self::as_instant_range) reads.
        ///
        /// Checks presence only, not that the times parse. Use it to route a
        /// value to the instant accessors or the date ones, since the date
        /// accessors answer for a whole day either way:
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::{date, datetime};
        ///
        /// let slot = Zeitraum::from_instants(
        ///     datetime!(2026-01-01 00:00 +01:00),
        ///     datetime!(2026-01-01 00:15 +01:00),
        /// );
        /// assert!(slot.is_instant_range());
        /// // The date pair still answers — for the whole day, which is not the
        /// // period this value means.
        /// assert_eq!(slot.whole_days(), Some(1));
        ///
        /// let january = Zeitraum {
        ///     startdatum: Some(date!(2026-01-01)),
        ///     enddatum: Some(date!(2026-01-31)),
        ///     ..Default::default()
        /// };
        /// assert!(!january.is_instant_range());
        /// # }
        /// ```
        #[must_use]
        pub fn is_instant_range(&self) -> bool {
            self.startdatum.is_some()
                && self.startuhrzeit.is_some()
                && self.enddatum.is_some()
                && self.enduhrzeit.is_some()
        }

        /// The exact length of the instant range, `end - start`.
        ///
        /// Unlike [`dauer_parsed`](Self::dauer_parsed), which reads the `dauer` string a
        /// sender wrote, this measures what the boundaries actually say — the
        /// number an interval-length check is run against.
        ///
        /// # Errors
        ///
        /// As [`as_instant_range`](Self::as_instant_range).
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::{Duration, macros::datetime};
        ///
        /// let slot = Zeitraum::from_instants(
        ///     datetime!(2026-01-01 00:00 +01:00),
        ///     datetime!(2026-01-01 00:15 +01:00),
        /// );
        /// assert_eq!(slot.instant_duration(), Some(Ok(Duration::minutes(15))));
        /// # }
        /// ```
        #[must_use]
        pub fn instant_duration(&self) -> Option<Result<time::Duration, ZeitpunktError>> {
            Some(self.as_instant_range()?.map(|r| r.end - r.start))
        }

        /// Whether `at` falls in `[start_instant, end_instant)`.
        ///
        /// A boundary that is absent is open: a `Zeitraum` with only a start
        /// contains everything from it on.
        ///
        /// `None` when the document does not say: no boundary is an instant, one
        /// is a date without a time of day, or one cannot be read. For a period of
        /// dates, ask [`contains`](Self::contains).
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::datetime;
        ///
        /// let slot = Zeitraum::from_instants(
        ///     datetime!(2026-01-01 00:00 +01:00),
        ///     datetime!(2026-01-01 00:15 +01:00),
        /// );
        /// assert_eq!(slot.contains_instant(datetime!(2026-01-01 00:00 +01:00)), Some(true));
        /// assert_eq!(slot.contains_instant(datetime!(2026-01-01 00:15 +01:00)), Some(false));
        /// // The same moment written in another offset compares equal.
        /// assert_eq!(slot.contains_instant(datetime!(2025-12-31 23:10 UTC)), Some(true));
        ///
        /// // A day has no instants until somebody says in which time zone.
        /// let day = Zeitraum {
        ///     startdatum: Some(time::macros::date!(2026-01-01)),
        ///     ..Default::default()
        /// };
        /// assert_eq!(day.contains_instant(datetime!(2030-01-01 00:00 UTC)), None);
        /// # }
        /// ```
        #[must_use]
        pub fn contains_instant(&self, at: OffsetDateTime) -> Option<bool> {
            let start = self.start_instant().transpose().ok()?;
            let end = self.end_instant().transpose().ok()?;
            let start_is_partial =
                start.is_none() && (self.startdatum.is_some() || self.startuhrzeit.is_some());
            let end_is_partial =
                end.is_none() && (self.enddatum.is_some() || self.enduhrzeit.is_some());
            if start_is_partial || end_is_partial || (start.is_none() && end.is_none()) {
                return None;
            }
            Some(start.is_none_or(|s| at >= s) && end.is_none_or(|e| at < e))
        }

        /// Builds a `Zeitraum` for the half-open instant range `[start, end)`.
        ///
        /// Fills all four fields, writing each time of day with the offset its
        /// `OffsetDateTime` carries, so
        /// [`as_instant_range`](Self::as_instant_range) returns what went in.
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// use rubo4e::current::Zeitraum;
        /// use time::macros::datetime;
        ///
        /// let start = datetime!(2026-01-01 00:00 +01:00);
        /// let slot = Zeitraum::from_instants(start, start + time::Duration::minutes(15));
        ///
        /// assert_eq!(slot.startuhrzeit.as_deref(), Some("00:00:00+01:00"));
        /// assert_eq!(slot.enduhrzeit.as_deref(),   Some("00:15:00+01:00"));
        /// assert_eq!(slot.as_instant_range(), Some(Ok(start..start + time::Duration::minutes(15))));
        /// # }
        /// ```
        #[must_use]
        pub fn from_instants(start: OffsetDateTime, end: OffsetDateTime) -> Zeitraum {
            Zeitraum {
                startdatum: Some(start.date()),
                startuhrzeit: Some(crate::offset_time::format(
                    start.time(),
                    Some(start.offset()),
                )),
                enddatum: Some(end.date()),
                enduhrzeit: Some(crate::offset_time::format(end.time(), Some(end.offset()))),
                ..Default::default()
            }
        }
    }

    /// Joins a date and a `format: "time"` string into one instant.
    fn combine(date: Date, uhrzeit: &str) -> Result<OffsetDateTime, ZeitpunktError> {
        let (time, offset) = crate::offset_time::parse(uhrzeit).map_err(ZeitpunktError::Time)?;
        let offset = offset.ok_or(ZeitpunktError::MissingOffset)?;
        Ok(date.with_time(time).assume_offset(offset))
    }
}

/// Why a `Zeitraum` boundary could not be resolved to an instant.
///
/// Returned by [`Zeitraum::start_instant`](crate::current::Zeitraum::start_instant)
/// and its siblings.
#[cfg(all(feature = "versioned", feature = "time"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "versioned", feature = "time"))))]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ZeitpunktError {
    /// The `startuhrzeit` / `enduhrzeit` string is not a time of day.
    #[error("{0}")]
    Time(#[from] crate::offset_time::OffsetTimeError),

    /// The time of day parsed but states no UTC offset, so it names a
    /// wall-clock reading rather than a moment.
    ///
    /// BO4E's own examples all carry one (`"18:00:00+01:00"`). Germany changes
    /// offset twice a year, so assuming `+01:00` is wrong for half of it and
    /// assuming UTC is wrong for all of it.
    #[error("time of day carries no UTC offset, so it does not name an instant")]
    MissingOffset,
}

// ── Messwertstatus — what a reading actually is ──────────────────────────────

#[cfg(feature = "versioned")]
mod messwertstatus_impl {
    use crate::current::Messwertstatus;

    impl Messwertstatus {
        /// Whether this status marks a value that carries usable data at all.
        ///
        /// `false` for `FEHLT`, `NICHT_VERWENDBAR`, and a status the schema does
        /// not define.
        ///
        /// ```
        /// # #[cfg(feature = "versioned")] {
        /// use rubo4e::current::Messwertstatus;
        ///
        /// assert!(Messwertstatus::Abgelesen.is_usable());
        /// assert!(Messwertstatus::Ersatzwert.is_usable());   // substituted, but a value
        /// assert!(!Messwertstatus::Fehlt.is_usable());
        /// assert!(!Messwertstatus::NichtVerwendbar.is_usable());
        /// assert!(!Messwertstatus::from_wire_lenient("FUTURE").is_usable());
        /// # }
        /// ```
        #[must_use]
        pub const fn is_usable(&self) -> bool {
            !matches!(
                self,
                Messwertstatus::Fehlt
                    | Messwertstatus::NichtVerwendbar
                    | Messwertstatus::Unknown(_)
            )
        }

        /// Whether this status marks a value that was **measured** rather than
        /// derived.
        ///
        /// `true` only for `ABGELESEN`.
        #[must_use]
        pub const fn is_measured(&self) -> bool {
            matches!(self, Messwertstatus::Abgelesen)
        }

        /// Whether this status marks a value that stands **in place of** a
        /// measurement: `ERSATZWERT`, `VORSCHLAGSWERT`, `PROGNOSEWERT`,
        /// `VORLAEUFIGERWERT`, `ENERGIEMENGESUMMIERT`,
        /// `ANGABE_FUER_LIEFERSCHEIN`.
        ///
        /// Every status is exactly one of measured, substitute, or unusable.
        #[must_use]
        pub const fn is_substitute(&self) -> bool {
            matches!(
                self,
                Messwertstatus::Ersatzwert
                    | Messwertstatus::Vorschlagswert
                    | Messwertstatus::Prognosewert
                    | Messwertstatus::Vorlaeufigerwert
                    | Messwertstatus::Energiemengesummiert
                    | Messwertstatus::AngabeFuerLieferschein
            )
        }
    }

    #[cfg(test)]
    mod tests {
        use super::Messwertstatus;

        /// The three predicates must partition the enum: exactly one holds for
        /// every variant, so a new status in the next release fails here rather
        /// than falling through every branch unnoticed.
        #[test]
        fn the_predicates_partition_every_variant() {
            for status in Messwertstatus::VARIANTS {
                let flags = [
                    status.is_measured(),
                    status.is_substitute(),
                    !status.is_usable(),
                ];
                assert_eq!(
                    flags.iter().filter(|f| **f).count(),
                    1,
                    "{} is in {} of the three classes",
                    status.as_wire(),
                    flags.iter().filter(|f| **f).count(),
                );
            }
        }

        #[test]
        fn the_catch_all_is_not_treated_as_a_clean_reading() {
            assert!(!Messwertstatus::from_wire_lenient("FUTURE").is_usable());
            assert!(!Messwertstatus::from_wire_lenient("FUTURE").is_measured());
            assert!(!Messwertstatus::from_wire_lenient("FUTURE").is_substitute());
        }
    }
}

// ── Umschaltzeit — the HT/NT switching time ──────────────────────────────────

#[cfg(all(feature = "versioned", feature = "time"))]
mod umschaltzeit_impl {
    use super::OffsetTimeResult;
    use crate::current::Umschaltzeit;

    impl Umschaltzeit {
        /// Parses `umschaltzeit` into a time of day and its UTC offset.
        ///
        /// Returns `None` when the field is absent.
        ///
        /// # Errors
        ///
        /// [`OffsetTimeError`](crate::offset_time::OffsetTimeError).
        #[must_use]
        pub fn umschaltzeit_parsed(&self) -> Option<OffsetTimeResult> {
            Some(crate::offset_time::parse(self.umschaltzeit.as_deref()?))
        }
    }
}

// ── Rechnung ─────────────────────────────────────────────────────────────────

#[cfg(all(feature = "versioned", feature = "time"))]
mod rechnung_impl {
    use crate::current::Rechnung;
    use time::Date;

    impl Rechnung {
        /// Returns the billing period as `(start, end)` dates.
        ///
        /// Reads from `rechnungsperiode.startdatum` / `rechnungsperiode.enddatum`.
        /// Returns `None` when `rechnungsperiode` is absent or either boundary
        /// date is missing.
        ///
        /// Both boundaries are **inclusive**; see the [boundary conventions] on
        /// `Zeitraum`.
        ///
        /// [boundary conventions]: crate::current::Zeitraum#boundary-conventions
        ///
        /// ```no_run
        /// # #[cfg(all(feature = "versioned", feature = "time"))] {
        /// # use rubo4e::current::Rechnung;
        /// # use time::macros::date;
        /// let r: Rechnung = todo!();
        /// if let Some(period) = r.billing_period() {
        ///     println!("invoice period: {} – {} inclusive", period.start(), period.end());
        ///     let billed = period.contains(&date!(2026-01-31));
        /// }
        /// # }
        /// ```
        #[must_use]
        pub fn billing_period(&self) -> Option<std::ops::RangeInclusive<Date>> {
            self.rechnungsperiode.as_ref()?.as_inclusive_range()
        }

        /// Invoice issue date — the calendar date of `rechnungsdatum`.
        ///
        /// BO4E types the field as a timestamp (`format: date-time`), but BDEW
        /// INVOIC transmits it as DTM+137 qualifier 102, a bare `YYYYMMDD`, so
        /// senders pin it to midnight in their own offset. Dropping the
        /// time-of-day keeps date comparisons from comparing offsets.
        ///
        /// The date is taken **in the offset the payload carries**; use
        /// [`Rechnung::rechnungsdatum`] to normalise first.
        #[must_use]
        pub fn rechnungsdatum_date(&self) -> Option<Date> {
            self.rechnungsdatum.map(|dt| dt.date())
        }

        /// Payment due date — the calendar date of `faelligkeitsdatum`.
        ///
        /// Same date-only reading as [`rechnungsdatum_date`](Self::rechnungsdatum_date);
        /// BDEW INVOIC carries this as DTM+92 with qualifier 102.
        #[must_use]
        pub fn faelligkeitsdatum_date(&self) -> Option<Date> {
            self.faelligkeitsdatum.map(|dt| dt.date())
        }
    }
}

// ── Rechnung — decimal accessors ─────────────────────────────────────────────

#[cfg(all(feature = "versioned", feature = "decimal"))]
mod rechnung_decimal_impl {
    use crate::current::Rechnung;

    impl Rechnung {
        /// The sum of the advance payments.
        ///
        /// `None` when there are none, when one has no amount or another
        /// currency than the first, or when the sum is out of range: a partial
        /// sum would look complete.
        #[must_use]
        pub fn vorauszahlungen_summe(&self) -> Option<rust_decimal::Decimal> {
            let payments = self.vorauszahlungen.as_deref()?;
            let currency = &payments.first()?.betrag.as_ref()?.waehrung;
            payments
                .iter()
                .try_fold(rust_decimal::Decimal::ZERO, |sum, payment| {
                    let betrag = payment.betrag.as_ref()?;
                    sum.checked_add(betrag.wert.filter(|_| betrag.waehrung == *currency)?)
                })
        }
    }
}

// ── Rechnung — versioned-only accessors ──────────────────────────────────────

#[cfg(feature = "versioned")]
mod rechnung_versioned_impl {
    use crate::current::{Rechnung, Rechnungsposition};

    impl Rechnung {
        /// Iterates over all invoice line items (`rechnungspositionen`).
        ///
        /// Yields nothing when `rechnungspositionen` is `None` or empty.
        ///
        /// ```no_run
        /// # #[cfg(feature = "versioned")] {
        /// # use rubo4e::current::Rechnung;
        /// let r: Rechnung = todo!();
        /// for pos in r.positions() {
        ///     println!("pos {}: {:?}", pos.positionsnummer.unwrap_or(0), pos.positionstext);
        /// }
        /// # }
        /// ```
        pub fn positions(&self) -> impl Iterator<Item = &Rechnungsposition> {
            self.rechnungspositionen.as_deref().into_iter().flatten()
        }
    }
}

// ── Zahlungsinformation — checked bank identifiers on demand ─────────────────

#[cfg(feature = "versioned")]
mod zahlungsinformation_impl {
    use crate::current::Zahlungsinformation;
    use crate::error::IdentifierError;
    use crate::identifiers::{Bic, Iban};

    /// `iban` and `bic` are strings, because invoices often carry a masked IBAN
    /// (`DE89 **** **** 3000`), which must not make the invoice unreadable.
    impl Zahlungsinformation {
        /// Parses `iban` as a checksum-verified [`Iban`].
        ///
        /// Returns `None` when the field is absent, so "not stated" and "stated
        /// but invalid" stay distinguishable. Grouping spaces and lowercase are
        /// normalised, so a value copied from a bank statement parses.
        ///
        /// # Errors
        ///
        /// [`IdentifierError`], typically
        /// [`InvalidChecksum`](IdentifierError::InvalidChecksum) for a mistyped
        /// or masked value.
        ///
        /// ```
        /// # #[cfg(feature = "versioned")] {
        /// use rubo4e::current::Zahlungsinformation;
        ///
        /// let stated = |iban: &str| Zahlungsinformation {
        ///     iban: Some(iban.into()),
        ///     ..Default::default()
        /// };
        ///
        /// let z = stated("DE89 3704 0044 0532 0130 00");
        /// assert_eq!(z.iban_checked().unwrap().unwrap().bankleitzahl(), Some("37040044"));
        ///
        /// assert!(stated("DE89 **** **** **** 3000").iban_checked().unwrap().is_err());
        /// assert!(Zahlungsinformation::default().iban_checked().is_none());
        /// # }
        /// ```
        #[must_use]
        pub fn iban_checked(&self) -> Option<Result<Iban, IdentifierError>> {
            Some(Iban::new(self.iban.as_deref()?))
        }

        /// Parses `bic` as a [`Bic`], verifying the ISO 9362 grammar.
        ///
        /// Returns `None` when the field is absent. ISO 9362 defines no
        /// checksum, so this verifies the shape and nothing more.
        ///
        /// # Errors
        ///
        /// [`IdentifierError`] if the value is neither 8 nor 11 characters, or
        /// carries a digit where the standard requires a letter.
        #[must_use]
        pub fn bic_checked(&self) -> Option<Result<Bic, IdentifierError>> {
            Some(Bic::new(self.bic.as_deref()?))
        }
    }
}

// ── Marktlokation / Bilanzierung / TechnischeRessource — the market rules ────

#[cfg(feature = "versioned")]
pub use marktregeln_impl::Aggregationszustaendigkeit;

#[cfg(feature = "versioned")]
mod marktregeln_impl {
    use crate::current::{
        Abwicklungsmodell, Aggregationsverantwortung, Bilanzierung, EMobilitaetsart, Marktlokation,
        TechnischeRessource, TechnischeRessourceVerbrauchsart,
    };
    use crate::error::IdentifierError;
    use crate::identifiers::{BilanzierungsgebietId, BilanzkreisId};

    impl Marktlokation {
        /// Parses `bilanzierungsgebiet` as a [`BilanzierungsgebietId`]: an EIC
        /// of object type `'Y'` (Area).
        ///
        /// The field stays a `String` because BO4E names no format for it. MaBiS
        /// (BNetzA BK6-24-174, Anlage 3, Kapitel 3.5) does: *"Jedes BG ist durch
        /// einen eindeutigen Energy Identification Code (EIC) zu kennzeichnen"*.
        ///
        /// Returns `None` when the field is absent.
        ///
        /// # Errors
        ///
        /// [`IdentifierError`] when the value is not a 16-character EIC of object
        /// type `'Y'`.
        ///
        /// ```
        /// # #[cfg(feature = "versioned")] {
        /// use rubo4e::current::Marktlokation;
        ///
        /// let malo = Marktlokation {
        ///     bilanzierungsgebiet: Some("11YN-0000-0001-Q".into()),
        ///     ..Default::default()
        /// };
        /// assert!(malo.bilanzierungsgebiet_checked().unwrap().is_ok());
        ///
        /// // An `X` code is a party, never an area.
        /// let wrong = Marktlokation {
        ///     bilanzierungsgebiet: Some("11XSUEDWESTSTRO8".into()),
        ///     ..Default::default()
        /// };
        /// assert!(wrong.bilanzierungsgebiet_checked().unwrap().is_err());
        /// assert!(Marktlokation::default().bilanzierungsgebiet_checked().is_none());
        /// # }
        /// ```
        #[must_use]
        pub fn bilanzierungsgebiet_checked(
            &self,
        ) -> Option<Result<BilanzierungsgebietId, IdentifierError>> {
            Some(BilanzierungsgebietId::new(
                self.bilanzierungsgebiet.as_deref()?,
            ))
        }
    }

    /// Who aggregates the Energiemenge of a Marktlokation — including the state
    /// BO4E has no value for.
    ///
    /// [`Aggregationsverantwortung`] has `UENB` and `VNB`. In the e-mobility
    /// Modell 2 of BNetzA **BK6-20-160** the responsibility rests (BDEW
    /// Anwendungshilfe v1.3, § 1.6.2: *"Beim Wechsel in das Modell 2 ruht die
    /// Aggregationsverantwortung für die Energiemenge der MaLo (NB oder ÜNB)"*).
    /// On the wire that is an absent `aggregationsverantwortung` together with
    /// Modell 2; the absent field alone says nothing.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[non_exhaustive]
    pub enum Aggregationszustaendigkeit {
        /// `aggregationsverantwortung = UENB`.
        Uebertragungsnetzbetreiber,
        /// `aggregationsverantwortung = VNB`.
        Verteilnetzbetreiber,
        /// Nobody holds it: Modell 2, and no `aggregationsverantwortung` stated.
        Ruhend,
        /// No `aggregationsverantwortung`, and nothing that says it ruht.
        ///
        /// BO4E declares the field optional and most payloads omit it, so this is
        /// the common case — not an error.
        Unbekannt,
    }

    impl Bilanzierung {
        /// Parses `bilanzkreis` as an electricity [`BilanzkreisId`]: an EIC of
        /// object type `'X'` or `'Y'` with a valid check character.
        ///
        /// The field stays a `String`: BO4E does not describe it, and gas
        /// balance groups are not EICs (Trading Hub Europe numbers them
        /// `THE0BFH…`), so a gas value returns an error here and still decodes.
        /// Returns `None` when the field is absent.
        ///
        /// # Errors
        ///
        /// [`IdentifierError`] when the value is not such an EIC.
        ///
        /// ```
        /// # #[cfg(feature = "versioned")] {
        /// use rubo4e::current::Bilanzierung;
        /// use rubo4e::identifiers::EicType;
        ///
        /// let with = |bk: &str| Bilanzierung { bilanzkreis: Some(bk.into()), ..Default::default() };
        ///
        /// let strom = with("11YBK-BEISPIEL-1").bilanzkreis_checked().unwrap().unwrap();
        /// assert_eq!(strom.eic_type(), EicType::Area);
        /// assert!(with("THE0BFH123456789").bilanzkreis_checked().unwrap().is_err());
        /// assert!(Bilanzierung::default().bilanzkreis_checked().is_none());
        /// # }
        /// ```
        #[must_use]
        pub fn bilanzkreis_checked(&self) -> Option<Result<BilanzkreisId, IdentifierError>> {
            Some(BilanzkreisId::new(self.bilanzkreis.as_deref()?))
        }

        /// `true` if `abwicklungsmodell` is
        /// [`Modell2`](Abwicklungsmodell::Modell2) — the ladevorgangscharfe model
        /// of BK6-20-160.
        #[must_use]
        pub fn is_modell_2(&self) -> bool {
            self.abwicklungsmodell == Some(Abwicklungsmodell::Modell2)
        }

        /// Who aggregates, in the three states the market rules need plus "not
        /// stated".
        ///
        /// ```
        /// # #[cfg(feature = "versioned")] {
        /// use rubo4e::convenience::Aggregationszustaendigkeit;
        /// use rubo4e::current::{Abwicklungsmodell, Aggregationsverantwortung, Bilanzierung};
        ///
        /// // Modell 2 and nobody named: it ruht.
        /// let modell2 = Bilanzierung {
        ///     abwicklungsmodell: Some(Abwicklungsmodell::Modell2),
        ///     ..Default::default()
        /// };
        /// assert_eq!(
        ///     modell2.aggregationszustaendigkeit(),
        ///     Aggregationszustaendigkeit::Ruhend,
        /// );
        /// assert!(modell2.aggregation_ruht());
        ///
        /// // An absent field *alone* says nothing at all.
        /// assert_eq!(
        ///     Bilanzierung::default().aggregationszustaendigkeit(),
        ///     Aggregationszustaendigkeit::Unbekannt,
        /// );
        ///
        /// // A named holder is a named holder, whatever the model.
        /// let vnb = Bilanzierung {
        ///     abwicklungsmodell: Some(Abwicklungsmodell::Modell2),
        ///     aggregationsverantwortung: Some(Aggregationsverantwortung::Vnb),
        ///     ..Default::default()
        /// };
        /// assert_eq!(
        ///     vnb.aggregationszustaendigkeit(),
        ///     Aggregationszustaendigkeit::Verteilnetzbetreiber,
        /// );
        /// # }
        /// ```
        #[must_use]
        pub fn aggregationszustaendigkeit(&self) -> Aggregationszustaendigkeit {
            match self.aggregationsverantwortung {
                Some(Aggregationsverantwortung::Uenb) => {
                    Aggregationszustaendigkeit::Uebertragungsnetzbetreiber
                }
                Some(Aggregationsverantwortung::Vnb) => {
                    Aggregationszustaendigkeit::Verteilnetzbetreiber
                }
                // An out-of-schema value decoded leniently says nothing reliable.
                Some(Aggregationsverantwortung::Unknown(_)) => {
                    Aggregationszustaendigkeit::Unbekannt
                }
                None if self.is_modell_2() => Aggregationszustaendigkeit::Ruhend,
                None => Aggregationszustaendigkeit::Unbekannt,
            }
        }

        /// `true` where the Aggregationsverantwortung ruht.
        #[must_use]
        pub fn aggregation_ruht(&self) -> bool {
            self.aggregationszustaendigkeit() == Aggregationszustaendigkeit::Ruhend
        }
    }

    impl TechnischeRessource {
        /// `true` if either `emobilitaetsart` is stated or
        /// `technischeRessourceVerbrauchsart` is `E_MOBILITAET`.
        ///
        /// [`Marktlokation.verbrauchsart`](crate::current::Verbrauchsart) has no
        /// value for e-mobility.
        #[must_use]
        pub fn is_emobilitaet(&self) -> bool {
            self.emobilitaetsart
                .as_ref()
                .is_some_and(crate::Bo4eEnum::is_known)
                || self.technische_ressource_verbrauchsart
                    == Some(TechnischeRessourceVerbrauchsart::EMobilitaet)
        }

        /// `true` if `emobilitaetsart` is
        /// [`EMobilitaetsladesaeule`](EMobilitaetsart::EMobilitaetsladesaeule) —
        /// the precondition BK6-20-160 Modell 2 states for the Marktlokation.
        ///
        /// ```
        /// # #[cfg(feature = "versioned")] {
        /// use rubo4e::current::{
        ///     EMobilitaetsart, TechnischeRessource, TechnischeRessourceVerbrauchsart,
        /// };
        ///
        /// let ladesaeule = TechnischeRessource {
        ///     emobilitaetsart: Some(EMobilitaetsart::EMobilitaetsladesaeule),
        ///     technische_ressource_verbrauchsart:
        ///         Some(TechnischeRessourceVerbrauchsart::EMobilitaet),
        ///     ..Default::default()
        /// };
        /// assert!(ladesaeule.is_emobilitaet());
        /// assert!(ladesaeule.is_emobilitaetsladesaeule());
        ///
        /// // A wallbox is e-mobility, but it is not a Ladesäule.
        /// let wallbox = TechnischeRessource {
        ///     emobilitaetsart: Some(EMobilitaetsart::Wallbox),
        ///     ..Default::default()
        /// };
        /// assert!(wallbox.is_emobilitaet());
        /// assert!(!wallbox.is_emobilitaetsladesaeule());
        /// # }
        /// ```
        #[must_use]
        pub fn is_emobilitaetsladesaeule(&self) -> bool {
            self.emobilitaetsart == Some(EMobilitaetsart::EMobilitaetsladesaeule)
        }
    }
}

// ── Preisstaffel — tier bounds and tier selection ────────────────────────────

#[cfg(all(feature = "versioned", feature = "decimal"))]
pub use preisstaffel_impl::PreisstaffelSliceExt;

#[cfg(all(feature = "versioned", feature = "decimal"))]
mod preisstaffel_impl {
    use crate::current::Preisstaffel;
    use rust_decimal::Decimal;

    impl Preisstaffel {
        /// Returns `true` if `value` lies within this tier's own stated bounds,
        /// `staffelgrenzeVon ..= staffelgrenzeBis`. An absent bound is unbounded
        /// on that side.
        ///
        /// # This is *not* how a tier is selected
        ///
        /// BO4E's tiers can leave gaps — the schema's own example is
        /// `0 – 1000, 1001 – 2000` — and it rules that a value in a gap
        /// (`1000.6`) *"rutscht in die obere Zone"*. No single tier can honour
        /// that; the decision needs the whole list. Use
        /// [`select_for`](PreisstaffelSliceExt::select_for) to pick a tier, and
        /// this only to ask about one tier in isolation.
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "decimal"))] {
        /// use rubo4e::current::Preisstaffel;
        /// use rust_decimal::Decimal;
        ///
        /// let tier = Preisstaffel {
        ///     staffelgrenze_von: Some(Decimal::ZERO),
        ///     staffelgrenze_bis: Some(Decimal::from(1000)),
        ///     ..Default::default()
        /// };
        /// assert!(tier.contains(Decimal::from(1000)), "both bounds are inclusive");
        /// assert!(!tier.contains(Decimal::from(1001)));
        /// # }
        /// ```
        #[must_use]
        pub fn contains(&self, value: Decimal) -> bool {
            self.staffelgrenze_von.is_none_or(|von| value >= von)
                && self.staffelgrenze_bis.is_none_or(|bis| value <= bis)
        }
    }

    /// Picking the price tier that applies to a quantity.
    ///
    /// Implemented for `[Preisstaffel]`, so it works on the `preisstaffeln` /
    /// `staffeln` field of every type that carries one — `Preisposition`,
    /// `LastvariablePreisposition`, `TarifPreisposition`, and `AufAbschlag`.
    #[cfg_attr(docsrs, doc(cfg(all(feature = "versioned", feature = "decimal"))))]
    pub trait PreisstaffelSliceExt {
        /// Returns the tier that applies to `value`, or `None` if it falls below
        /// every tier or above all of them.
        ///
        /// # The gap rule
        ///
        /// BO4E states tier bounds like `0 – 1000, 1001 – 2000` and rules that a
        /// value *between* two tiers *"rutscht in die obere Zone / Staffel"*, so
        /// `1000.6` bills at the `1001 – 2000` rate. A `von <= x <= bis` scan
        /// finds no tier for it at all.
        ///
        /// What satisfies both cases: **the tier with the smallest
        /// `staffelgrenzeBis` still ≥ `value`**, provided `value` reaches the
        /// lowest `staffelgrenzeVon`. Slice order is irrelevant. An absent bound
        /// is unbounded on that side, so an open-topped final tier catches
        /// everything above the last stated one.
        ///
        /// ```
        /// # #[cfg(all(feature = "versioned", feature = "decimal"))] {
        /// use rubo4e::convenience::PreisstaffelSliceExt;
        /// use rubo4e::current::Preisstaffel;
        /// use rust_decimal::Decimal;
        ///
        /// fn tier(von: i64, bis: i64, preis: i64) -> Preisstaffel {
        ///     Preisstaffel {
        ///         staffelgrenze_von: Some(Decimal::from(von)),
        ///         staffelgrenze_bis: Some(Decimal::from(bis)),
        ///         preis: Some(Decimal::from(preis)),
        ///         ..Default::default()
        ///     }
        /// }
        /// let staffeln = [tier(0, 1000, 30), tier(1001, 2000, 25)];
        ///
        /// let price = |v| staffeln.select_for(v).and_then(|s| s.preis);
        ///
        /// assert_eq!(price(Decimal::from(1000)), Some(Decimal::from(30)));  // upper bound: inside
        /// assert_eq!(price(Decimal::new(10006, 1)), Some(Decimal::from(25))); // in the gap: upward
        /// assert!(price(Decimal::from(5000)).is_none());                    // above every tier
        /// assert!(price(Decimal::from(-1)).is_none());                      // below every tier
        /// # }
        /// ```
        fn select_for(&self, value: Decimal) -> Option<&Preisstaffel>;
    }

    impl PreisstaffelSliceExt for [Preisstaffel] {
        fn select_for(&self, value: Decimal) -> Option<&Preisstaffel> {
            // Below the lowest stated floor there is no tier at all. A tier with
            // no `von` is unbounded below, so its presence removes the floor.
            let below_floor = self
                .iter()
                .all(|s| s.staffelgrenze_von.is_some_and(|von| value < von));
            if self.is_empty() || below_floor {
                return None;
            }

            // The tier whose ceiling is the tightest one still at or above the
            // value. An absent ceiling is +∞ and therefore always a candidate,
            // but loses to any stated ceiling that also fits.
            self.iter()
                .filter(|s| s.staffelgrenze_bis.is_none_or(|bis| value <= bis))
                .min_by(|a, b| match (a.staffelgrenze_bis, b.staffelgrenze_bis) {
                    (Some(x), Some(y)) => x.cmp(&y),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                })
        }
    }
}
