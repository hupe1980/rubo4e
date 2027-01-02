//! Interval series: placing, auditing and totalling, and building them.

#![cfg(all(feature = "time", feature = "decimal", feature = "json"))]

use rubo4e::current::{
    Energiemenge, Lastgang, Menge, Mengeneinheit, Messart, Messwertstatus, Zeitraum, Zeitreihe,
    Zeitreihenwert,
};
use rubo4e::identifiers::ObisCode;
use rubo4e::json::Bo4eJsonExt as _;
use rubo4e::timeseries::{
    gas_day_start, german_midnight, Bo4eTimeSeries, IntervalLength, IntervalReading, SeriesError,
    TotalError, UnplacedReason,
};
use rust_decimal::Decimal;
use std::ops::Range;
use time::macros::{date, datetime};
use time::{Duration, OffsetDateTime};

const T0: OffsetDateTime = datetime!(2026-01-01 00:00 +01:00);
const QUARTER: Duration = Duration::minutes(15);

fn value(range: Range<OffsetDateTime>, wert: impl Into<Decimal>) -> Zeitreihenwert {
    Zeitreihenwert {
        wert: Some(wert.into()),
        zeitraum: Some(Zeitraum::from_instants(range.start, range.end)),
        ..Default::default()
    }
}

/// The `n`th quarter-hour from `T0`.
fn quarter(n: i32) -> Range<OffsetDateTime> {
    T0 + QUARTER * n..T0 + QUARTER * (n + 1)
}

fn menge(wert: i64, einheit: Mengeneinheit) -> Menge {
    Menge {
        wert: Some(wert.into()),
        einheit: Some(einheit),
        ..Default::default()
    }
}

fn power(werte: Vec<Zeitreihenwert>) -> Lastgang {
    Lastgang {
        messgroesse: Some(Mengeneinheit::Kw),
        zeit_intervall_laenge: Some(menge(1, Mengeneinheit::ViertelStunde)),
        werte: Some(werte),
        ..Default::default()
    }
}

fn energy(werte: Vec<Zeitreihenwert>) -> Zeitreihe {
    Zeitreihe {
        einheit: Some(Mengeneinheit::Kwh),
        werte: Some(werte),
        ..Default::default()
    }
}

fn kwh(wert: i64) -> Result<(Decimal, Mengeneinheit), TotalError> {
    Ok((wert.into(), Mengeneinheit::Kwh))
}

// ─── From the wire ───────────────────────────────────────────────────────────

#[test]
fn an_hour_from_the_wire_is_complete_and_totals_to_energy() {
    let slots: Vec<String> = [400, 480, 512, 408]
        .iter()
        .zip(["00:00", "00:15", "00:30", "00:45", "01:00"].windows(2))
        .map(|(kw, t)| {
            format!(
                r#"{{"_typ":"ZEITREIHENWERT","wert":"{kw}.0","zeitraum":{{"_typ":"ZEITRAUM",
                   "startdatum":"2026-01-01","startuhrzeit":"{}:00+01:00",
                   "enddatum":"2026-01-01","enduhrzeit":"{}:00+01:00"}}}}"#,
                t[0], t[1]
            )
        })
        .collect();
    let lastgang = Lastgang::from_json(format!(
        r#"{{"_typ":"LASTGANG","messgroesse":"KW","obisKennzahl":"1-0:1.8.0",
           "zeitIntervallLaenge":{{"_typ":"MENGE","wert":"15","einheit":"MINUTE"}},
           "werte":[{}]}}"#,
        slots.join(",")
    ))
    .expect("valid Lastgang");

    let report = lastgang.audit();
    assert!(report.is_usable(), "{report:?}");
    assert_eq!(report.covered, Duration::HOUR);
    assert_eq!(report.coverage_ratio(), Some(1.0));
    assert_eq!(lastgang.total(), kwh(450));
}

/// The schema lists `zeitIntervallLaenge` as required and allows `null`.
#[test]
fn a_lastgang_without_an_interval_length_is_read_and_written() {
    let lastgang =
        Lastgang::from_json(r#"{"_typ":"LASTGANG","zeitIntervallLaenge":null}"#).unwrap();
    assert_eq!(lastgang.interval_length(), None);
    assert!(lastgang
        .to_json()
        .unwrap()
        .contains(r#""zeitIntervallLaenge":null"#));
}

// ─── Audit ───────────────────────────────────────────────────────────────────

#[test]
fn gaps_and_overlaps_are_found_and_counted_once() {
    let report = power(vec![value(quarter(0), 1), value(quarter(2), 1)]).audit();
    assert_eq!(report.gaps, [quarter(1)]);
    assert_eq!(report.missing(), QUARTER);
    assert_eq!(report.covered, QUARTER * 2);

    let shifted = T0 + Duration::minutes(10)..T0 + Duration::minutes(25);
    let report = power(vec![value(quarter(0), 1), value(shifted, 1)]).audit();
    assert_eq!(report.overlaps, [T0 + Duration::minutes(10)..T0 + QUARTER]);
    assert_eq!(report.covered, Duration::minutes(25));

    // One long entry over two short ones is one overlap.
    let long = T0..T0 + Duration::HOUR;
    let inside = vec![
        value(long, 1),
        value(quarter(0), 1),
        value(quarter(1), 1),
        value(quarter(3), 1),
    ];
    let report = energy(inside).audit();
    assert_eq!(report.overlaps, [T0..T0 + QUARTER * 2, quarter(3)]);
    assert_eq!(report.covered, Duration::HOUR);
    assert!(!report.is_complete());
}

#[test]
fn a_period_shows_what_the_series_cannot_know() {
    let lastgang = power(vec![value(quarter(-4), 1), value(quarter(0), 1)]);
    let report = lastgang.audit_over(T0..T0 + Duration::HOUR);
    assert_eq!(report.gaps, [T0 + QUARTER..T0 + Duration::HOUR]);
    assert_eq!(report.coverage_ratio(), Some(0.25));
    assert_eq!(report.period, Some(T0..T0 + Duration::HOUR));
}

#[test]
fn an_entry_without_a_place_is_listed_with_the_reason() {
    let dates_only = Zeitraum {
        startdatum: Some(date!(2026 - 01 - 01)),
        enddatum: Some(date!(2026 - 01 - 01)),
        ..Default::default()
    };
    let without_offset = Zeitraum {
        startuhrzeit: Some("00:00:00".into()),
        enduhrzeit: Some("00:15:00".into()),
        ..dates_only.clone()
    };
    let empty = Zeitraum::from_instants(T0, T0);
    let backward = Zeitraum::from_instants(T0 + QUARTER, T0);
    let werte = [
        Some(dates_only),
        Some(without_offset),
        Some(empty),
        Some(backward),
        None,
    ]
    .map(|zeitraum| Zeitreihenwert {
        zeitraum,
        ..value(quarter(0), 1)
    });

    let report = energy(werte.to_vec()).audit();
    let reasons: Vec<_> = report.unplaced.iter().map(|u| &u.reason).collect();
    assert!(matches!(
        reasons[..],
        [
            UnplacedReason::NotAnInstantRange,
            UnplacedReason::Malformed(_),
            UnplacedReason::NotForward,
            UnplacedReason::NotForward,
            UnplacedReason::MissingZeitraum,
        ]
    ));
    assert_eq!(report.period, None);
    assert!(!report.is_complete());
}

#[test]
fn order_is_reported_and_does_not_matter() {
    let lastgang = power(vec![value(quarter(1), 480), value(quarter(0), 400)]);
    let report = lastgang.audit();
    assert!(report.out_of_order && report.is_complete());
    assert_eq!(lastgang.total(), kwh(220));
}

/// No number is as unusable as a status of `FEHLT`.
#[test]
fn a_value_is_usable_with_a_number_and_a_fitting_status() {
    let mut werte: Vec<_> = (0..4).map(|n| value(quarter(n), 1)).collect();
    werte[0].wert = None;
    werte[1].status = Some(Messwertstatus::Fehlt);
    werte[2].status = Some(Messwertstatus::Ersatzwert);
    let report = power(werte).audit();
    assert_eq!(report.unusable, [0, 1]);
    assert!(report.is_complete() && !report.is_usable());
}

/// `wertherkunft` is the status of every value that states none.
#[test]
fn the_series_status_applies_to_entries_without_one() {
    let mut zeitreihe = energy(vec![value(quarter(0), 1), value(quarter(1), 1)]);
    zeitreihe.wertherkunft = Some(Messwertstatus::Fehlt);
    zeitreihe.werte.as_mut().unwrap()[1].status = Some(Messwertstatus::Abgelesen);
    assert_eq!(zeitreihe.audit().unusable, [0]);
    assert!(matches!(
        zeitreihe.total(),
        Err(TotalError::Unusable { index: 0, .. })
    ));
    let first = zeitreihe.intervals().next().unwrap();
    assert_eq!(first.status, Some(Messwertstatus::Fehlt));
}

/// `01:30+02:00` and `00:30+01:00` are the same instant.
#[test]
fn offsets_are_resolved_before_intervals_are_compared() {
    let summer = time::macros::offset!(+2);
    let same = quarter(2).start.to_offset(summer)..quarter(2).end.to_offset(summer);
    let report = power(vec![value(quarter(2), 1), value(same, 1)]).audit();
    assert_eq!(report.overlaps, [quarter(2)]);
}

#[test]
fn intervals_read_back_as_they_were_written() {
    for start in [
        datetime!(2026-06-30 23:45 +02:00),
        datetime!(2026-06-30 23:45 UTC),
        datetime!(2026-06-30 23:45:00.5 -05:30),
    ] {
        let written = Zeitraum::from_instants(start, start + QUARTER);
        let read = Zeitraum::from_json(written.to_json().unwrap()).unwrap();
        assert_eq!(read.as_instant_range(), Some(Ok(start..start + QUARTER)));
    }
}

// ─── Clock changes ───────────────────────────────────────────────────────────

fn daily(days: &[Range<OffsetDateTime>]) -> Lastgang {
    Lastgang {
        messgroesse: Some(Mengeneinheit::Kwh),
        zeit_intervall_laenge: Some(menge(1, Mengeneinheit::Tag)),
        werte: Some(days.iter().cloned().map(|d| value(d, 1)).collect()),
        ..Default::default()
    }
}

#[test]
fn a_day_of_23_or_25_hours_is_one_day() {
    for day in [date!(2026 - 03 - 29), date!(2026 - 10 - 25)] {
        let next = day.next_day().unwrap();
        let electricity = german_midnight(day)..german_midnight(next);
        let gas = gas_day_start(day.previous_day().unwrap())..gas_day_start(day);
        for range in [electricity, gas] {
            assert_ne!(range.end - range.start, Duration::DAY);
            assert!(daily(std::slice::from_ref(&range)).audit().is_complete());
            // The same instants written in UTC.
            let utc = range.start.to_offset(time::UtcOffset::UTC)
                ..range.end.to_offset(time::UtcOffset::UTC);
            assert!(daily(&[utc]).audit().is_complete());
            // Two hours short.
            let short = range.start..range.end - Duration::hours(2);
            assert_eq!(daily(&[short]).audit().wrong_length, [0]);
        }

        // The same day in quarter-hours: 92 or 100 of them.
        let quarters: Vec<_> = (0..)
            .map(|n| german_midnight(day) + QUARTER * n)
            .take_while(|from| *from < german_midnight(next))
            .map(|from| value(from..from + QUARTER, 4))
            .collect();
        assert!(matches!(quarters.len(), 92 | 100));
        let expected = Decimal::from(quarters.len());
        let lastgang = power(quarters);
        let period = german_midnight(day)..german_midnight(next);
        assert!(lastgang.audit_over(period.clone()).is_usable());
        assert_eq!(
            lastgang.total_over(period),
            Ok((expected, Mengeneinheit::Kwh))
        );
    }
}

#[test]
fn interval_lengths_follow_the_unit() {
    use Mengeneinheit as E;
    for (wert, unit, expected) in [
        (15, E::Minute, Some(IntervalLength::Exact(QUARTER))),
        (1, E::Tag, Some(IntervalLength::Days(1))),
        (2, E::Woche, Some(IntervalLength::Days(14))),
        (1, E::Quartal, Some(IntervalLength::Months(3))),
        (1, E::Jahr, Some(IntervalLength::Months(12))),
        (0, E::Tag, None),
        (-15, E::Minute, None),
        (15, E::Kwh, None),
    ] {
        assert_eq!(IntervalLength::from_menge(&menge(wert, unit)), expected);
    }

    let month = german_midnight(date!(2026 - 03 - 01))..german_midnight(date!(2026 - 04 - 01));
    assert!(IntervalLength::Months(1).matches(&month));
    assert!(!IntervalLength::Months(2).matches(&month));
    let to_february =
        german_midnight(date!(2027 - 12 - 31))..german_midnight(date!(2028 - 02 - 29));
    assert!(IntervalLength::Months(2).matches(&to_february));
}

// ─── Total ───────────────────────────────────────────────────────────────────

#[test]
fn a_total_is_complete_or_an_error() {
    let two = || vec![value(quarter(0), 400), value(quarter(1), 480)];
    assert_eq!(power(two()).total(), kwh(220));
    assert_eq!(energy(two()).total(), kwh(880));

    let mut with_gap = two();
    with_gap.push(value(quarter(3), 1));
    assert_eq!(
        power(with_gap).total(),
        Err(TotalError::Missing(quarter(2)))
    );

    let mut doubled = two();
    doubled.push(value(quarter(1), 480));
    assert_eq!(
        power(doubled).total(),
        Err(TotalError::Overlapping(quarter(1)))
    );

    let mut without_number = two();
    without_number[1].wert = None;
    assert_eq!(
        power(without_number).total(),
        Err(TotalError::Unusable {
            index: 1,
            range: quarter(1)
        })
    );

    let mut zero_for_missing = two();
    zero_for_missing[0].status = Some(Messwertstatus::Fehlt);
    assert!(matches!(
        energy(zero_for_missing).total(),
        Err(TotalError::Unusable { index: 0, .. })
    ));

    let mut unplaced = two();
    unplaced[1].zeitraum = None;
    assert_eq!(
        power(unplaced).total(),
        Err(TotalError::Unplaced {
            index: 1,
            reason: UnplacedReason::MissingZeitraum
        })
    );
    assert_eq!(power(vec![]).total(), Err(TotalError::Empty));
}

#[test]
fn a_total_over_a_period_covers_it_exactly() {
    let lastgang = power((0..8).map(|n| value(quarter(n), 4)).collect());
    let hour = T0..T0 + Duration::HOUR;
    assert_eq!(lastgang.total_over(hour.clone()), kwh(4));
    assert_eq!(
        lastgang.total_over(hour.start..T0 + Duration::hours(3)),
        Err(TotalError::Missing(
            T0 + Duration::hours(2)..T0 + Duration::hours(3)
        ))
    );
    assert!(matches!(
        lastgang.total_over(T0 + Duration::minutes(5)..hour.end),
        Err(TotalError::CrossesPeriod { index: 0, .. })
    ));
}

/// An unusable value outside the period does not matter.
#[test]
fn a_total_over_a_period_ignores_the_rest() {
    let mut werte: Vec<_> = (0..8).map(|n| value(quarter(n), 4)).collect();
    werte[7].wert = None;
    assert_eq!(power(werte).total_over(T0..T0 + Duration::HOUR), kwh(4));
}

#[test]
fn some_values_have_no_total() {
    let with_unit = |einheit| Zeitreihe {
        einheit,
        ..energy(vec![value(quarter(0), 1)])
    };
    assert_eq!(with_unit(None).total(), Err(TotalError::NoUnit));
    assert_eq!(
        with_unit(Some(Mengeneinheit::Prozent)).total(),
        Err(TotalError::UnitWithoutTotal(Mengeneinheit::Prozent))
    );
    assert_eq!(
        with_unit(Some(Mengeneinheit::Kubikmeter)).total(),
        Ok((Decimal::ONE, Mengeneinheit::Kubikmeter))
    );
    let peaks = Zeitreihe {
        messart: Some(Messart::Maximalwert),
        ..with_unit(Some(Mengeneinheit::Kw))
    };
    assert_eq!(peaks.total(), Err(TotalError::PeakValues));
}

/// Five minutes are 0.0833… hours; rounding each of them gives 11.999….
#[test]
fn energy_is_rounded_once() {
    let five = Duration::minutes(5);
    let werte = (0..12)
        .map(|n| value(T0 + five * n..T0 + five * (n + 1), 12))
        .collect();
    assert_eq!(power(werte).total(), kwh(12));
}

#[test]
fn a_total_out_of_range_is_an_error() {
    let werte = vec![
        value(quarter(0), Decimal::MAX),
        value(quarter(1), Decimal::MAX),
    ];
    assert_eq!(energy(werte.clone()).total(), Err(TotalError::Overflow));
    assert_eq!(power(werte).total(), Err(TotalError::Overflow));
}

#[test]
fn errors_say_which_interval() {
    let text = power(vec![value(quarter(0), 1), value(quarter(2), 1)])
        .total()
        .unwrap_err()
        .to_string();
    assert!(text.contains("2026-01-01 0:15:00"), "{text}");
}

// ─── Readings ────────────────────────────────────────────────────────────────

/// The same hour as three BO4E types.
#[test]
fn every_shape_gives_the_same_energy() {
    let hour = T0..T0 + Duration::HOUR;
    let energiemenge = Energiemenge {
        menge: Some(menge(120, Mengeneinheit::Kwh)),
        zeitraum: Some(Zeitraum::from_instants(hour.start, hour.end)),
        ..Default::default()
    };
    let expected = (Decimal::from(120), Mengeneinheit::Kwh);
    assert_eq!(
        energiemenge.interval().unwrap().quantity(),
        Some(expected.clone())
    );
    assert_eq!(
        power(vec![value(hour.clone(), 120)]).total(),
        Ok(expected.clone())
    );
    assert_eq!(energy(vec![value(hour, 120)]).total(), Ok(expected));
    assert_eq!(
        Energiemenge::default().interval(),
        Err(UnplacedReason::MissingZeitraum)
    );
}

#[test]
fn a_series_is_rebuilt_from_its_readings() {
    let obis = ObisCode::new("1-0:1.8.0").unwrap();
    let mut original = power(vec![value(quarter(0), 400), value(quarter(1), 480)]);
    original.obis_kennzahl = Some(obis);
    original.werte.as_mut().unwrap()[1].status = Some(Messwertstatus::Ersatzwert);
    let length = original.zeit_intervall_laenge.clone().unwrap();
    assert_eq!(
        Lastgang::from_intervals(length, original.intervals()),
        Ok(original)
    );
}

#[test]
fn readings_that_do_not_belong_together_are_refused() {
    let reading = |n, wert: i64, unit: Option<Mengeneinheit>| {
        IntervalReading::new(quarter(n), Some(wert.into()), unit)
    };
    let (kwh_, kw, mwh) = (Mengeneinheit::Kwh, Mengeneinheit::Kw, Mengeneinheit::Mwh);

    let converted =
        Zeitreihe::from_intervals([reading(0, 5, Some(kwh_.clone())), reading(1, 2, Some(mwh))]);
    assert_eq!(converted.unwrap().total(), kwh(2_005));

    for other in [Some(kw), None] {
        assert_eq!(
            Zeitreihe::from_intervals([
                reading(0, 5, Some(kwh_.clone())),
                reading(1, 2, other.clone())
            ]),
            Err(SeriesError::Unit {
                index: 1,
                found: other,
                expected: Some(kwh_.clone())
            })
        );
    }

    let (import, export) = (
        ObisCode::new("1-0:1.8.0").unwrap(),
        ObisCode::new("1-0:2.8.0").unwrap(),
    );
    let registers = [
        reading(0, 5, Some(kwh_.clone())).with_obis(&import),
        reading(1, 5, Some(kwh_)).with_obis(&export),
    ];
    assert_eq!(
        Zeitreihe::from_intervals(registers),
        Err(SeriesError::Register { index: 1 })
    );
}

/// An `Energiemenge` has no status, so a missing value must not become one.
#[test]
fn a_missing_value_does_not_become_an_energiemenge() {
    let reading = IntervalReading::new(quarter(0), Some(Decimal::ZERO), Some(Mengeneinheit::Kwh));
    assert!(reading.to_energiemenge().is_some());
    let missing = reading.with_status(Messwertstatus::Fehlt);
    assert!(missing.to_energiemenge().is_none());
    assert_eq!(missing.quantity(), None);
}

/// Nothing is missing from no time, so an empty period would pass every check.
#[test]
fn an_empty_or_reversed_period_is_refused() {
    let lastgang = power(vec![value(quarter(0), 1)]);
    for period in [T0..T0, T0 + QUARTER..T0] {
        assert!(!lastgang.audit_over(period.clone()).is_complete());
        assert_eq!(lastgang.total_over(period), Err(TotalError::EmptyPeriod));
    }
}

/// A peak read from a series stays a peak on its own.
#[test]
fn a_peak_keeps_its_kind() {
    let peaks = Zeitreihe {
        einheit: Some(Mengeneinheit::Kw),
        messart: Some(Messart::Maximalwert),
        ..energy(vec![value(quarter(0), 7)])
    };
    let peak = peaks.intervals().next().unwrap();
    assert_eq!(peak.quantity(), None);
    assert!(peak.to_energiemenge().is_none());

    assert_eq!(
        Zeitreihe::from_intervals([peak.clone()]),
        Ok(peaks.clone()),
        "the kind is written back"
    );
    assert_eq!(
        Lastgang::from_intervals(menge(1, Mengeneinheit::ViertelStunde), [peak.clone()]),
        Err(SeriesError::PeakValues)
    );
    let mean = IntervalReading::new(quarter(1), Some(Decimal::ONE), Some(Mengeneinheit::Kw))
        .with_messart(Messart::Mittelwert);
    assert_eq!(
        Zeitreihe::from_intervals([peak, mean]),
        Err(SeriesError::Messart { index: 1 })
    );
}

#[test]
fn a_reading_that_does_not_go_forward_is_refused() {
    let reading = |range| IntervalReading::new(range, Some(Decimal::ONE), Some(Mengeneinheit::Kwh));
    let backwards = reading(Range {
        start: T0 + QUARTER,
        end: T0,
    });
    assert_eq!(backwards.quantity(), None);
    assert_eq!(
        Zeitreihe::from_intervals([reading(quarter(0)), backwards]),
        Err(SeriesError::NotForward { index: 1 })
    );
}
