//! Auditing and totalling a day and a year of quarter-hours:
//! `cargo bench --bench timeseries_perf --all-features`.

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use rubo4e::current::{Lastgang, Menge, Mengeneinheit, Zeitraum, Zeitreihenwert};
use rubo4e::json::Bo4eJsonExt as _;
use rubo4e::timeseries::{german_midnight, Bo4eTimeSeries as _};
use rust_decimal::Decimal;
use std::hint::black_box;
use time::{macros::date, Duration};

fn lastgang(entries: u32, unit: Mengeneinheit) -> Lastgang {
    let start = german_midnight(date!(2026 - 01 - 01));
    let quarter = Duration::minutes(15);
    let werte = (0..entries)
        .map(|i| {
            let from = start + quarter * i;
            Zeitreihenwert {
                wert: Some(Decimal::new(4_000_000 + i64::from(i), 4)),
                zeitraum: Some(Zeitraum::from_instants(from, from + quarter)),
                ..Default::default()
            }
        })
        .collect();
    Lastgang {
        messgroesse: Some(unit),
        zeit_intervall_laenge: Some(Menge {
            wert: Some(Decimal::from(15)),
            einheit: Some(Mengeneinheit::Minute),
            ..Default::default()
        }),
        werte: Some(werte),
        ..Default::default()
    }
}

fn series(c: &mut Criterion) {
    let mut group = c.benchmark_group("timeseries");
    group.sample_size(20);
    for (span, entries) in [("day", 96), ("year", 35_040)] {
        group.throughput(Throughput::Elements(u64::from(entries)));
        let power = lastgang(entries, Mengeneinheit::Kw);
        let energy = lastgang(entries, Mengeneinheit::Kwh);
        let json = power.to_json().expect("writable");
        assert!(power.audit().is_usable() && power.total().is_ok() && energy.total().is_ok());

        group.bench_function(BenchmarkId::new("audit", span), |b| {
            b.iter(|| black_box(&power).audit());
        });
        group.bench_function(BenchmarkId::new("total_of_power", span), |b| {
            b.iter(|| black_box(&power).total());
        });
        group.bench_function(BenchmarkId::new("total_of_energy", span), |b| {
            b.iter(|| black_box(&energy).total());
        });
        group.bench_function(BenchmarkId::new("from_json", span), |b| {
            b.iter(|| Lastgang::from_json(black_box(&json)));
        });
    }
    group.finish();
}

criterion_group!(timeseries_perf, series);
criterion_main!(timeseries_perf);
