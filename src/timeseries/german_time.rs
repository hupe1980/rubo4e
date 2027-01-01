//! German legal time, which the energy market counts its days in.

use time::{Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcOffset};

const CET: UtcOffset = time::macros::offset!(+1);
const CEST: UtcOffset = time::macros::offset!(+2);

/// The start of a day in German legal time, as an instant.
///
/// The electricity market's day runs from midnight to midnight, so it has 23 or
/// 25 hours when the clock changes.
///
/// Uses the rule in force since 1996: summer time from the last Sunday in March
/// to the last Sunday in October.
///
/// ```
/// use rubo4e::timeseries::german_midnight;
/// use time::{macros::date, Duration};
///
/// let day = german_midnight(date!(2026 - 03 - 29))..german_midnight(date!(2026 - 03 - 30));
/// assert_eq!(day.end - day.start, Duration::hours(23));
/// ```
#[must_use]
pub fn german_midnight(date: Date) -> OffsetDateTime {
    at(date, Time::MIDNIGHT)
}

/// The start of a gas day: six o'clock in German legal time.
///
/// ```
/// use rubo4e::timeseries::gas_day_start;
/// use time::macros::{date, datetime};
///
/// assert_eq!(gas_day_start(date!(2026 - 07 - 01)), datetime!(2026-07-01 06:00 +02:00));
/// ```
#[must_use]
pub fn gas_day_start(date: Date) -> OffsetDateTime {
    at(date, time::macros::time!(06:00))
}

/// A local time that the clock change neither skips nor repeats.
fn at(date: Date, time: Time) -> OffsetDateTime {
    let winter = date.with_time(time).assume_offset(CET);
    if offset_at(winter) == CEST {
        date.with_time(time).assume_offset(CEST)
    } else {
        winter
    }
}

fn offset_at(instant: OffsetDateTime) -> UtcOffset {
    let Some(utc) = instant.checked_to_offset(UtcOffset::UTC) else {
        return CET;
    };
    let summer = change(utc.year(), Month::March)..change(utc.year(), Month::October);
    if matches!(summer, std::ops::Range { start: Some(s), end: Some(e) } if s <= utc && utc < e) {
        CEST
    } else {
        CET
    }
}

/// 01:00 UTC on the last Sunday of a month with 31 days.
fn change(year: i32, month: Month) -> Option<OffsetDateTime> {
    let last = Date::from_calendar_date(year, month, 31).ok()?;
    let sunday = last - Duration::days(i64::from(last.weekday().number_days_from_sunday()));
    Some(sunday.with_hms(1, 0, 0).ok()?.assume_utc())
}

/// The clock reading in Germany.
pub(super) fn local(instant: OffsetDateTime) -> Option<PrimitiveDateTime> {
    let local = instant.checked_to_offset(offset_at(instant))?;
    Some(PrimitiveDateTime::new(local.date(), local.time()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::{date, datetime};

    #[test]
    fn the_clock_changes_on_the_last_sunday() {
        // 2026: 29 March and 25 October. 2027: 28 March and 31 October.
        for (before, after) in [
            (datetime!(2026-03-29 00:59:59 UTC), CEST),
            (datetime!(2026-10-25 00:59:59 UTC), CET),
            (datetime!(2027-03-28 00:59:59 UTC), CEST),
            (datetime!(2027-10-31 00:59:59 UTC), CET),
        ] {
            assert_ne!(offset_at(before), after);
            assert_eq!(offset_at(before + Duration::SECOND), after);
        }
    }

    #[test]
    fn days_have_their_real_length() {
        for (day, hours) in [
            (date!(2026 - 03 - 28), 24),
            (date!(2026 - 03 - 29), 23),
            (date!(2026 - 10 - 24), 24),
            (date!(2026 - 10 - 25), 25),
        ] {
            let next = day.next_day().unwrap();
            assert_eq!(
                german_midnight(next) - german_midnight(day),
                Duration::hours(hours)
            );
        }
        // The gas day around the change starts the evening before.
        let gas_day = gas_day_start(date!(2026 - 03 - 29)) - gas_day_start(date!(2026 - 03 - 28));
        assert_eq!(gas_day, Duration::hours(23));
    }

    #[test]
    fn the_ends_of_the_calendar_do_not_panic() {
        for date in [Date::MIN, Date::MAX] {
            let _ = local(german_midnight(date));
            let _ = local(gas_day_start(date));
        }
    }
}
