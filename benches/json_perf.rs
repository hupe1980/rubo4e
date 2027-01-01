//! Reading and writing one document: `cargo bench --bench json_perf --all-features`.

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use rubo4e::{
    current::{AnyBo, Marktlokation, Vertrag},
    json::Bo4eJsonExt,
};
use std::hint::black_box;

const MARKTLOKATION: [(&str, &str); 3] = [
    (
        "minimal",
        include_str!("../tests/golden/marktlokation_minimal.json"),
    ),
    (
        "typical",
        include_str!("../tests/golden/marktlokation_typical.json"),
    ),
    (
        "large",
        include_str!("../tests/perf/marktlokation_filebacked_large.json"),
    ),
];
const VERTRAG: [(&str, &str); 3] = [
    (
        "minimal",
        include_str!("../tests/golden/vertrag_minimal.json"),
    ),
    (
        "typical",
        include_str!("../tests/golden/vertrag_typical.json"),
    ),
    (
        "large",
        include_str!("../tests/perf/vertrag_filebacked_large.json"),
    ),
];

fn document<T: Bo4eJsonExt>(c: &mut Criterion, name: &str, samples: [(&str, &str); 3]) {
    let mut group = c.benchmark_group(name);
    for (size, text) in samples {
        group.throughput(Throughput::Bytes(text.len() as u64));
        group.bench_with_input(BenchmarkId::new("from_json", size), text, |b, text| {
            b.iter(|| T::from_json(black_box(text)).expect("valid sample"));
        });
        group.bench_with_input(BenchmarkId::new("any_bo", size), text, |b, text| {
            b.iter(|| AnyBo::from_json(black_box(text)).expect("valid sample"));
        });
        let value = T::from_json(text).expect("valid sample");
        group.bench_function(BenchmarkId::new("to_json", size), |b| {
            b.iter(|| black_box(&value).to_json().expect("writable"));
        });
        group.bench_function(BenchmarkId::new("to_json_canonical", size), |b| {
            b.iter(|| black_box(&value).to_json_canonical().expect("writable"));
        });
    }
    group.finish();
}

fn json(c: &mut Criterion) {
    document::<Marktlokation>(c, "marktlokation", MARKTLOKATION);
    document::<Vertrag>(c, "vertrag", VERTRAG);
}

criterion_group!(json_perf, json);
criterion_main!(json_perf);
