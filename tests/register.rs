//! Consumption from meter states.

#![cfg(all(feature = "time", feature = "decimal", feature = "versioned"))]

use rubo4e::current::{
    Menge, Mengeneinheit, Messwert, Messwertstatus, Messwertstatuszusatz as Zusatz, Zaehlwerk,
};
use rubo4e::timeseries::ConsumptionError;
use rust_decimal::Decimal;
use time::macros::datetime;
use time::{Duration, OffsetDateTime};

const T0: OffsetDateTime = datetime!(2026-01-01 00:00 +01:00);

fn reading(day: i64, stand: impl Into<Decimal>) -> Messwert {
    Messwert {
        zeitpunkt: Some(T0 + Duration::days(day)),
        wert: Some(Menge {
            wert: Some(stand.into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn with(zusatz: Zusatz, reading: Messwert) -> Messwert {
    Messwert {
        messwertstatuszusatz: Some(zusatz),
        ..reading
    }
}

fn in_unit(unit: Mengeneinheit, mut reading: Messwert) -> Messwert {
    reading.wert.as_mut().unwrap().einheit = Some(unit);
    reading
}

/// A six-digit register.
fn register(messwerte: Vec<Messwert>) -> Zaehlwerk {
    Zaehlwerk {
        vorkommastelle: Some(6),
        messwerte: Some(messwerte),
        ..Default::default()
    }
}

fn consumed(register: &Zaehlwerk) -> Result<Decimal, ConsumptionError> {
    register.consumption().map(|c| c.wert)
}

#[test]
fn differences_add_up_whatever_the_order() {
    let mut r = register(vec![
        reading(2, 1_250),
        reading(0, 1_000),
        reading(1, 1_100),
    ]);
    r.einheit = Some(Mengeneinheit::Kwh);
    r.wandlerfaktor = Some(Decimal::from(40));
    let c = r.consumption().unwrap();
    assert_eq!(c.wert, Decimal::from(250 * 40));
    assert_eq!(c.einheit, Some(Mengeneinheit::Kwh));
    assert_eq!(c.range, T0..T0 + Duration::days(2));
}

/// Three digits misread, and the naive rule bills 999 990.
#[test]
fn a_falling_register_is_an_error() {
    assert_eq!(
        consumed(&register(vec![reading(0, 5_000), reading(1, 4_990)])),
        Err(ConsumptionError::Decreased {
            index: 1,
            from: 5_000.into(),
            to: 4_990.into()
        })
    );
}

#[test]
fn a_checked_overflow_is_counted() {
    let over = || {
        vec![
            reading(0, 999_998),
            with(Zusatz::Z85Realerzaehlerueberlaufgeprueft, reading(1, 12)),
        ]
    };
    assert_eq!(consumed(&register(over())), Ok(Decimal::from(14)));

    let mut unknown_width = register(over());
    unknown_width.vorkommastelle = None;
    assert_eq!(
        consumed(&unknown_width),
        Err(ConsumptionError::UnknownCapacity { index: 1 })
    );
}

#[test]
fn a_state_the_register_cannot_show_is_an_error() {
    for stand in [1_000_000, -1] {
        assert_eq!(
            consumed(&register(vec![reading(0, 0), reading(1, stand)])),
            Err(ConsumptionError::ExceedsRegister {
                index: 1,
                stand: stand.into()
            })
        );
    }
    let highest = register(vec![reading(0, 0), reading(1, Decimal::new(9_999_999, 1))]);
    assert!(highest.consumption().is_ok());
}

/// Also when the reading that carries the mark has no usable value.
#[test]
fn a_meter_exchange_is_found_on_any_reading_but_the_first() {
    let exchange = with(Zusatz::Z78Geraetewechsel, reading(1, 1_100));
    let mut unusable = exchange.clone();
    unusable.messwertstatus = Some(Messwertstatus::Fehlt);
    for middle in [exchange, unusable] {
        assert_eq!(
            consumed(&register(vec![
                reading(0, 1_000),
                middle,
                reading(2, 1_200)
            ])),
            Err(ConsumptionError::MeterExchange { index: 1 })
        );
    }

    let new_meter = with(Zusatz::Z78Geraetewechsel, reading(0, 0));
    assert_eq!(
        consumed(&register(vec![reading(1, 50), new_meter])),
        Ok(Decimal::from(50))
    );
}

/// A reading that cannot be used at the edge shortens the period, visibly.
#[test]
fn the_result_says_which_period_it_covers() {
    let mut last = reading(31, 2_000);
    last.messwertstatus = Some(Messwertstatus::Fehlt);
    let c = register(vec![reading(0, 1_000), reading(30, 1_900), last])
        .consumption()
        .unwrap();
    assert_eq!(c.range.end, T0 + Duration::days(30));
}

#[test]
fn units_are_converted_or_refused() {
    use Mengeneinheit::{Kubikmeter, Kwh, Mwh};
    // The register states no unit, so the first reading's counts.
    let r = register(vec![
        in_unit(Kwh, reading(0, 1_000)),
        in_unit(Mwh, reading(1, 2)),
    ]);
    let c = r.consumption().unwrap();
    assert_eq!((c.wert, c.einheit), (Decimal::from(1_000), Some(Kwh)));

    let mixed = register(vec![
        in_unit(Kwh, reading(0, 1)),
        in_unit(Kubikmeter, reading(1, 2)),
    ]);
    assert_eq!(consumed(&mixed), Err(ConsumptionError::Unit { index: 1 }));
}

/// The difference of two demands is not a consumption.
#[test]
fn a_register_that_does_not_count_is_refused() {
    let r = register(vec![
        in_unit(Mengeneinheit::Kw, reading(0, 10)),
        in_unit(Mengeneinheit::Kw, reading(1, 12)),
    ]);
    assert_eq!(
        consumed(&r),
        Err(ConsumptionError::UnitWithoutConsumption(Mengeneinheit::Kw))
    );
}

#[test]
fn readings_that_say_too_little_are_refused() {
    assert_eq!(
        consumed(&register(vec![reading(0, 1)])),
        Err(ConsumptionError::TooFewReadings { count: 1 })
    );
    assert_eq!(
        consumed(&Zaehlwerk::default()),
        Err(ConsumptionError::TooFewReadings { count: 0 })
    );
    let mut undated = reading(1, 5);
    undated.zeitpunkt = None;
    assert_eq!(
        consumed(&register(vec![reading(0, 1), undated])),
        Err(ConsumptionError::Undated { index: 1 })
    );
    assert_eq!(
        consumed(&register(vec![reading(0, 1), reading(0, 2)])),
        Err(ConsumptionError::Contradiction { index: 1 })
    );
}

#[test]
fn a_consumption_out_of_range_is_an_error() {
    let mut r = Zaehlwerk {
        messwerte: Some(vec![reading(0, 0), reading(1, Decimal::MAX)]),
        wandlerfaktor: Some(Decimal::from(2)),
        ..Default::default()
    };
    assert_eq!(consumed(&r), Err(ConsumptionError::Overflow));
    r.vorkommastelle = Some(i64::MAX);
    assert_eq!(r.register_capacity(), None);
    assert_eq!(consumed(&r), Err(ConsumptionError::Overflow));
}

#[test]
fn two_readings_suffice() {
    let r = Zaehlwerk {
        wandlerfaktor: Some(Decimal::from(40)),
        ..register(vec![])
    };
    let between = r.consumption_between(&reading(0, 1_000), &reading(31, 1_050));
    assert_eq!(between.unwrap().wert, Decimal::from(2_000));
    assert!(matches!(
        r.consumption_between(&reading(0, 2), &reading(1, 1)),
        Err(ConsumptionError::Decreased { index: 1, .. })
    ));
}
