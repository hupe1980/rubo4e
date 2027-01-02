+++
title = "Testing"
description = "How rubo4e is tested: schema drift guards, golden files, property tests, fuzzing, and payloads from BO4E-python, go-bo4e and BO4E-dotnet."
weight = 80
+++

`just ci` runs the checks CI runs, except those that need the network or another
toolchain: `just check-msrv`, `just compat-python` and the publish dry-run. The layers:

| Layer | Purpose | Location | Run |
|-------|---------|----------|-----|
| 0. Drift guard | Committed codegen matches the schemas | `tests/generated_contract.rs` | `cargo test --features versioned --test generated_contract` |
| 1. Golden | Wire round-trip | `tests/golden/` | `cargo test --features json,versioned --test golden` |
| 2. Snapshot | JSON Schema output stability | `tests/snapshots/` | `cargo test --all-features --test schemars_snapshots` |
| 3. Property | Identifier, enum and date round-trips | `tests/proptest_roundtrips.rs` | `cargo test --all-features --test proptest_roundtrips` |
| 4. Fuzz | Panic safety | `fuzz/` | `cargo +nightly fuzz run <target>` |
| 5. Compat | Cross-implementation interop | `tests/compat/` | `cargo test --features json,versioned --test compat` |
| 6. Doctest | Documentation is executable | rustdoc in `src/` | `cargo test --all-features --doc` |
| 7. Feature matrix | Every feature builds warning-free | CI job / justfile | `just lint-features` |

`time` and `decimal` change field types, so `just test-schema-fallback` runs the suite
again with both off.

Two Criterion benches measure speed: `benches/json_perf.rs` (reading, writing and
canonical output) and `benches/timeseries_perf.rs` (audit and total of a year of
quarter-hours).

## Layer 0 — Schema Drift Guards

These tests compare the committed `src/generated/` with `generator/schemas/`:

- every schema emitted exactly one Rust module, and no module is left over
- every struct stamps the `_typ` its schema pins
- every struct stamps the `_version` its schema declares
- `BoTyp` / `ComTyp` variants are named after the structs they discriminate
- no two BO4E wire values collapse onto one Rust enum variant

`just check-docs-drift` regenerates and diffs, catching anything these assertions
do not name. See [Code Generator](@/docs/generator.md#drift-guards).

## Layer 1 — Golden Tests

Deserialize committed BO4E payloads, re-serialize with `to_json()`, and
check the result decodes back to an equal value, with unknown fields preserved.

```
tests/golden/
├── vertrag_minimal.json        # only _typ + _version
├── vertrag_typical.json
├── marktlokation_{minimal,typical}.json
├── messlokation_{minimal,typical}.json
├── netzlokation_{minimal,typical}.json
├── rechnung_{minimal,typical}.json
├── bilanzierung_gas.json       # a balance group that is not an EIC
├── lastgang_minimal.json
├── lastgang_typical.json       # a clean quarter-hourly hour in kW
├── zeitreihe_minimal.json
└── zeitreihe_typical.json      # the same hour as kWh readings
```

The schema version is each file's `"_version"`; there is no version subdirectory.
The two time-series fixtures must also audit clean and have the same total of
450 kWh — see [Time Series & Units](@/docs/timeseries.md).

## Layer 2 — Snapshot Tests

`insta` snapshots of the `schemars` JSON Schema for `Marktlokation`, `Vertrag`
and `Sparte`. They need `schemars`, `versioned`, `time` and `decimal`. Review
intentional changes with `cargo insta review`; an unreviewed change fails CI.

## Layer 3 — Property-Based Tests

`proptest` (a plain dev-dependency) checks:

- every identifier type: `Display` ↔ `FromStr` round-trip, with strategies that
  generate the base and let `from_base` derive the check digit
- EIC object type and the restricted EIC types; OBIS spelling-independence and
  canonical form
- enum `Display` ↔ `FromStr` over every known variant (`Sparte`, `BoTyp`)
- dates as `YYYY-MM-DD`, and `null`
- any document: canonical output reads back as the same value

To generate valid identifiers in your own tests, see [Ecosystem](@/docs/ecosystem.md#proptest-property-testing).

## Layer 4 — Fuzz Testing

Feed arbitrary bytes to the deserializers and validators; any panic, stack
overflow or memory-safety violation is a failure. An `Err` is not.

CI **type-checks** the targets on every push (`fuzz/` is its own workspace);
`just check-fuzz` does the same locally. Running them needs nightly and
`cargo-fuzz`, locally or with the workflow's manual trigger:

```bash
cargo install cargo-fuzz
cargo +nightly fuzz run fuzz_document                   # until stopped
cargo +nightly fuzz run fuzz_document -- -runs=1000000  # bounded run
cargo +nightly fuzz run fuzz_document fuzz/artifacts/fuzz_document/<id>  # reproduce
```

| Target | |
|---|---|
| `fuzz_document` | reads any document through `AnyBo` and plain serde, writes it, validates it, walks it |
| `fuzz_timeseries` | audit and total of arbitrary series must agree |
| `fuzz_parse_identifiers` | every identifier, the duration and the time-of-day parser |

## Layer 5 — Cross-Implementation Compatibility

`tests/compat/generate/` holds small programs that use the real libraries,
BO4E-python, go-bo4e and BO4E-dotnet; their output is committed and read by the
tests. go-bo4e and BO4E-dotnet write an older envelope (`boTyp`,
`versionStruktur`), which rubo4e keeps as extension fields. BO4E-dotnet writes
enums as numbers unless it is told otherwise; such a document is refused, with
the path of the field.

`just compat-python` closes the loop: BO4E-python writes one filled document of every
type, rubo4e reads and writes them, and BO4E-python finds the same values. CI runs it
on every push.

```
tests/compat/
├── README.md     — how to regenerate the payloads
├── generate/     — python.py, python_types.py, main.go, Program.cs
├── python/       — marktlokation, messlokation, rechnung, vertrag; types (one of each)
├── go/           — marktlokation, rechnung
└── dotnet/       — marktlokation, rechnung, marktlokation_plain
```

## Layer 6 — Doctests

Every code block in the API reference is compiled and run, and the examples on
generated enums assert real values of the schema. A block that cannot run is marked
`no_run` and still compiled, or is plain text.

## Layer 7 — Feature Matrix

Every feature is checked alone and in common combinations, with warnings denied: in CI,
and locally with `just lint-features`.

## Other integration tests

| Test | Checks |
|---|---|
| `any_bo.rs` | `AnyBo` dispatch on `_typ`, including the reader's limits through it |
| `builder.rs` | typed-builder behaviour, with a compile-fail case under `tests/builder/ui/` |
| `current_series_alignment.rs` | only `src/lib.rs` names a series; everything else uses `current` |
| `enum_from_str.rs` | every enum has a strict `FromStr` that rejects anything `from_wire` rejects |
| `enum_strict.rs` | `VARIANTS`, `COUNT`, `iter_known`, `as_wire`, `from_wire` |
| `extension_paths.rs` | the recursive `Bo4eExtensions` check |
| `hash_keys.rs` | generated types as `HashMap` / `BTreeMap` keys; no `Hash` without `Eq` |
| `identifier_schemas.rs` | every identifier's schemars and utoipa output agree, with a valid example |
| `interval_conventions.rs` | each interval bound is read the way the schema states |
| `json_reader.rs` | limits, `_typ`, unknown fields and values, and the path in every error |
| `lokationsbuendel.rs` | the bundle audit against every published structure |
| `modell2.rs` | the BK6-20-160 Modell-2 answers on [Beyond the Schema](@/docs/beyond-the-schema.md) |
| `pinned_tag.rs` | the schema tag and MSRV are derived, not written out in workflows, recipes or the site config |
| `prelude_surface.rs` | the prelude re-exports every identifier; `Borrow<str>` agrees with `Hash` / `Ord` |
| `register.rs` | consumption of a register: overflow, exchange, units, gaps |
| `schema_descriptions.rs` | no Rust-facing prose reaches a published schema description |
| `serde_round_trip.rs` | serde round-trips and `_typ` / `_version` stamping |
| `site_examples.rs` | the README and site snippets still compile and mean what the prose says |
| `strict_decode.rs` | the recursive `Bo4eStrict` walker |
| `struct_sizes.rs` | identifiers are `Copy` and as large as their text |
| `timeseries.rs` | audit and totals, days of 23 and 25 hours, building a series |
| `utoipa_compile.rs` | key types implement `ToSchema` |
| `validation.rs` | the `garde` rules and `Validated<T>` |
| `zusatz_attribut.rs` | namespaced accessors on every type, and their wire form |
