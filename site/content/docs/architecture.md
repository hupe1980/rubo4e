+++
title = "Architecture"
description = "Workspace layout, module tree, and the feature-gate taxonomy — plus where the boundary sits between this library and your application code."
weight = 10
+++


## Workspace Layout

```
rubo4e/
├── Cargo.toml               — workspace root ([workspace] + [package name = "rubo4e"])
├── deny.toml                — cargo-deny policy (licences, advisories)
├── justfile                 — build / generate / test recipes
├── site/                    — this documentation site (Zola)
├── src/                     — rubo4e crate source
│   ├── lib.rs               — crate root; prelude, Bo4eTyped / Bo4eEnum / Bo4eStrict
│   ├── error.rs             — IdentifierError, LengthExpectation, UnknownVariant
│   ├── strict.rs            — StrictError and the JSON-path helpers Bo4eStrict emits
│   ├── convenience.rs       — hand-written ergonomic methods on generated types
│   ├── decimal_serde.rs     — reads a decimal from either wire spelling (string or number)
│   ├── time_serde.rs        — date_serde / opt_date_serde modules (time feature)
│   ├── offset_time.rs       — the `format: "time"` fields: time of day + UTC offset
│   ├── iso8601_duration.rs  — Zeitraum.dauer, refusing Y/M rather than approximating
│   ├── units.rs             — Mengeneinheit dimensions, conversion, energy ↔ power
│   ├── timeseries.rs        — interval series (audit) and register series (consumption)
│   ├── zusatz_attribut.rs   — namespaced ZusatzAttribute + typed AttributKey
│   ├── lokationsbuendel/     — the EDI@Energy Lokationsbündel codelist
│   │   ├── mod.rs           — Objekttyp / Flussrichtung / Objektrolle / Struktur
│   │   ├── codelist.rs      — the published 15 structures and 27 object codes
│   │   └── bo4e.rs          — the Lokationszuordnung view and audit_buendel
│   ├── schema_helpers.rs    — schemars schema_with= helpers (dates, every identifier)
│   ├── json/                — Bo4eJsonExt and the parsing hardening
│   │   ├── mod.rs           — the two output modes + the sorted serializer
│   │   ├── extension.rs     — LimitedExtensionMap, Bo4eExtensionData, Bo4eExtensions
│   │   ├── depth.rs         — the nesting-depth guard, as a Deserializer wrapper
│   │   └── limits.rs        — JsonParseLimits and the budgets
│   ├── identifiers/         — validated domain newtypes
│   │   ├── macros.rs        — trait boilerplate + §8.2 / EIC-restricted generators
│   │   ├── checksum.rs      — BDEW chapter-8 check-digit arithmetic (one impl)
│   │   ├── schema.rs        — pattern / description / example, read by both derives
│   │   ├── ascii_ids.rs     — NeloId, NebeId, CrId, SgId, SrId, TrId, PaketId
│   │   ├── lokationsbuendel_codes.rs — the two 13-digit Lokationsbündel codes
│   │   ├── zaehlpunkt.rs    — the 33-char Zählpunktbezeichnung (shared with MeloId) + Zaehlpunktart
│   │   ├── malo_id.rs, marktpartner_id.rs, melo_id.rs, bank.rs
│   │   └── eic_code.rs, bilanzkreis_id.rs, obis_code.rs, akiv_id.rs, …
│   ├── validation/          — garde-based cross-field validators
│   └── generated/           — written by generator; never pub outside crate
│       ├── mod.rs           — declares each series (versioned)
│       └── v202607/         — flat .rs files, one per BO/COM/enum type
│           ├── mod.rs       — re-exports all types + BoTyp / ComTyp / AnyBo
│           ├── marktlokation.rs
│           ├── vertrag.rs
│           └── …
│
├── generator/               — internal code generator; never published
│   ├── Cargo.toml
│   ├── src/
│   │   ├── main.rs
│   │   ├── parser.rs        — JSON Schema → AST
│   │   ├── inference.rs     — semantic type inference, where the schema is vague
│   │   ├── naming.rs        — BO4E wire values → Rust identifiers
│   │   └── emitter.rs       — AST → Rust source
│   ├── schemas/
│   │   └── v202607.1.0/     — pinned schema snapshot
│   └── tests/
│       ├── round_trip.rs    — generator snapshot tests
│       └── snapshots/       — expected generator output
│
├── fuzz/                    — cargo-fuzz targets (own workspace)
│   └── fuzz_targets/
│       ├── fuzz_deserialize_bilanzierung.rs
│       ├── fuzz_deserialize_kosten.rs
│       ├── fuzz_deserialize_lastgang.rs
│       ├── fuzz_deserialize_marktlokation.rs
│       ├── fuzz_deserialize_rechnung.rs
│       ├── fuzz_deserialize_vertrag.rs
│       ├── fuzz_deserialize_zeitreihenwert.rs
│       └── fuzz_parse_identifiers.rs
│
├── benches/                 — Criterion benches (json_perf, timeseries_perf)
├── examples/                — runnable usage examples
│   ├── builder.rs
│   └── serialize.rs
│
└── tests/                   — integration tests; see Testing
    ├── generated_contract.rs — drift guards: schemas ↔ committed generated code
    ├── golden/              — JSON payloads for round-trip tests
    ├── compat/              — cross-implementation compatibility vectors
    │   ├── python/
    │   └── go/
    └── snapshots/           — insta snapshots (schemars JSON Schema output)
```

## From schema to your imports

The generator is the only thing that writes `src/generated/`. Everything below it
is a re-export, which is why a schema bump never requires hand-editing types.

<figure>
<svg viewBox="0 0 860 200" xmlns="http://www.w3.org/2000/svg" role="img"
     aria-labelledby="pipeline-title pipeline-desc">
  <title id="pipeline-title">The rubo4e code-generation pipeline</title>
  <desc id="pipeline-desc">A pinned BO4E JSON Schema release is read by the generator
  binary, which writes Rust source into src/generated. That module is re-exported as
  rubo4e::v202607, which in turn is re-exported as the moving alias rubo4e::current.</desc>
  <defs>
    <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5"
            markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M0 0 10 5 0 10z" fill="currentColor"/>
    </marker>
    <style>
      .box  { fill: var(--bg-soft); stroke: var(--border); stroke-width: 1.5; }
      .gen  { fill: var(--accent-soft); stroke: var(--accent); stroke-width: 1.5; }
      .lbl  { fill: var(--fg); font: 600 13px var(--mono); }
      .sub  { fill: var(--fg-muted); font: 400 11px var(--sans); }
      .edge { stroke: var(--fg-muted); stroke-width: 1.5; fill: none; color: var(--fg-muted); }
      .edgelbl { fill: var(--fg-muted); font: 400 10.5px var(--sans); }
    </style>
  </defs>

  <rect class="box" x="4"   y="52" width="150" height="56" rx="9"/>
  <text class="lbl" x="79"  y="76"  text-anchor="middle">schemas/</text>
  <text class="sub" x="79"  y="94"  text-anchor="middle">pinned release</text>

  <rect class="gen" x="196" y="52" width="150" height="56" rx="9"/>
  <text class="lbl" x="271" y="76"  text-anchor="middle">generator/</text>
  <text class="sub" x="271" y="94"  text-anchor="middle">never published</text>

  <rect class="box" x="388" y="52" width="160" height="56" rx="9"/>
  <text class="lbl" x="468" y="76"  text-anchor="middle">src/generated/</text>
  <text class="sub" x="468" y="94"  text-anchor="middle">not public</text>

  <rect class="box" x="590" y="16"  width="176" height="56" rx="9"/>
  <text class="lbl" x="678" y="40"  text-anchor="middle">::v202607</text>
  <text class="sub" x="678" y="58"  text-anchor="middle">pins the series</text>

  <rect class="box" x="590" y="106" width="176" height="56" rx="9"/>
  <text class="lbl" x="678" y="130" text-anchor="middle">::current</text>
  <text class="sub" x="678" y="148" text-anchor="middle">tracks newest series</text>

  <path class="edge" d="M154 80 H190"  marker-end="url(#arrow)"/>
  <text class="edgelbl" x="172" y="72" text-anchor="middle">reads</text>

  <path class="edge" d="M346 80 H382"  marker-end="url(#arrow)"/>
  <text class="edgelbl" x="364" y="72" text-anchor="middle">writes</text>

  <path class="edge" d="M548 80 H570 Q582 80 582 68 V56 Q582 44 594 44" marker-end="url(#arrow)"/>
  <path class="edge" d="M548 80 H570 Q582 80 582 92 V122 Q582 134 594 134" marker-end="url(#arrow)"/>
  <text class="edgelbl" x="566" y="104" text-anchor="middle">re-exported as</text>
</svg>
<figcaption>
  Both import paths resolve to the same types. Choose <code>::current</code> to follow
  the newest schema series automatically, or the version module to stay on one series
  across a format-version cutover.
</figcaption>
</figure>

## What a generated type gives you

Every generated struct and enum carries the same trait surface, so nothing about
a type has to be looked up per type.

| | BO / COM structs | Enums |
|---|---|---|
| Always | `Debug`, `Clone`, `PartialEq`, `Default`&nbsp;\* | `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` |
| Without `json` | **`Eq`, `Hash`** | — |
| `versioned` | `Bo4eTyped` with `TYP` / `TYP_WIRE` / `SCHEMA_VERSION` / `SCHEMA_SERIES`, plus the `Bo4eObject` or `Bo4eComponent` marker, and `Bo4eStrict` | `Bo4eEnum`, `FromStr`, `Display`, `AsRef<str>`, `VARIANTS` / `COUNT` / `as_wire` / `from_wire` / `iter_known` |
| `json` | `Bo4eJsonExt`, `Bo4eExtensionData`, `Display` | — |
| `serde` | `Serialize`, `Deserialize` | `Serialize`, `Deserialize` |
| `builder` | `TypedBuilder` | — |
| `validate` | `garde::Validate` | — |
| `schemars` / `utoipa` | `JsonSchema` / `ToSchema` | `JsonSchema` / `ToSchema` |

\* `Default` is absent on the two structs BO4E declares a *required* field on
(`Lastgang`, `Tarif`) — a required field's type need not have one. Each gets a
feature-free `new(…)` taking those fields and defaulting the rest.

**The `_typ` facts are associated constants** on [`Bo4eTyped`]: `T::TYP`,
`T::TYP_WIRE`, `T::SCHEMA_VERSION`, `T::SCHEMA_SERIES`. Generic code therefore
needs no value and no `Default` bound — which is what stops `Lastgang` and
`Tarif` being silently excluded from anything written as `fn f<T: Default>()`.

`Bo4eTyped` covers **BOs and COMs alike**, so one bound reaches everything the
schema pins a `_typ` on — what a gate at a wire boundary wants. `Bo4eObject` and
`Bo4eComponent` are sealed markers over it, narrowing the set and binding
`Typ` to `BoTyp` or `ComTyp`. `ZusatzAttribut`, the one schema with no `_typ`,
implements none of the three.

Associated constants make a trait **not `dyn`-compatible**. Use `AnyBo` for a
heterogeneous collection: the traits are sealed, so `AnyBo` is the sum over
exactly `Bo4eObject`'s implementors, it carries the same facts as methods
(`schema_version()` and `schema_series()` return `Option`, since the `Unknown`
catch-all has no generated type), and it is `Clone + PartialEq + Serialize +
Deserialize` besides.

[`Bo4eTyped`]: https://docs.rs/rubo4e/latest/rubo4e/trait.Bo4eTyped.html

**`Eq` and `Hash` on structs move together**, and only without `json`. One type
blocks both: `serde_json::Value`, which reaches a generated struct through
`_additional` and `ZusatzAttribut.wert` and is neither, because it wraps `f64`.
With `json` off those become a zero-sized stub and a `String`, every remaining
field type is `Eq + Hash`, and a BO can key a `HashMap` — which a `Hash` without
an `Eq` could not.

**`Ord` on enums is declaration order**, `Unknown` last. A total order, which is
what `BTreeMap` and `sort()` need, but not a business ranking — and a release may
reorder the values, so never persist a sort key derived from it. Compare
`as_wire()` where the order must be stable across releases.

## Feature Gate Reference

| Feature | Default | Dependency | Description |
|---------|---------|------------|-------------|
| `identifiers` | ✓ | — | Identifier newtypes with serde, without the versioned schema; implies `serde` |
| `serde` | ✓ (via `identifiers`) | `serde` | `Serialize`/`Deserialize` on all types |
| `json` | — | `serde_json`, `indexmap` | `Bo4eJsonExt` (`to_json_*()`, hardened readers), `Bo4eExtensions`, the extension-data map; implies `serde` |
| `time` | — | `time` | `OffsetDateTime` for date-time fields, `Date` for date fields; `rubo4e::offset_time`, `rubo4e::iso8601_duration`; `rubo4e::time_serde` with `serde` |
| `decimal` | — | `rust_decimal` | `Decimal` for monetary/quantity fields; without it they are `String` and still accept a JSON number; implies `serde` |
| `builder` | — | `typed-builder` | Typed builder derives on all BO/COM structs; implies `versioned` |
| `validate` | — | `garde` | `.validate()` on all structs, recursive; `rubo4e::validation` |
| `schemars` | — | `schemars` | `JsonSchema` derive on all types; `rubo4e::schema_helpers`; implies `serde` |
| `utoipa` | — | `utoipa` | `ToSchema` derive on all types |
| `versioned` | — | — | The `v202607` and `current` modules; `rubo4e::convenience`, `strict`, `units`, `zusatz_attribut`, `LokationsbuendelExt`, and the `Bo4eEnum` / `Bo4eStrict` traits; implies `serde` |
| `versioned` + `time` | | | `rubo4e::timeseries`, and the `Zeitraum` / `Rechnung` accessors that return `time` types |
| `versioned` + `decimal` | | | `units` conversion arithmetic (`factor_to_base`, `conversion_factor`, `Menge::convert_to`); with `time`, the `Bo4eTimeSeries` aggregates |

`decimal` and `time` also enable the `JsonSchema` / `ToSchema` impls for their
types when `schemars` / `utoipa` are on — see
[Ecosystem](@/docs/ecosystem.md#the-decimal-and-time-schema-impls-hang-off-decimal-time).

## Design Boundary

This library provides **types** and **domain logic**. It ships no HTTP handlers or
extractors, no database migrations or driver integration, and nothing tied to an
application framework; compose `rubo4e` types with your own HTTP, persistence, or
messaging layer.

## Code Generation Policy

The generator (`generator/`) is the only component that writes to `src/generated/`.
Generated code is **committed to the repository** so that:

1. `cargo build` works without running the generator
2. Code review can inspect schema-driven changes as an ordinary diff

Committing it means nothing at build time forces the output to match the schemas,
so `tests/generated_contract.rs` and `just check-docs-drift` supply that force:
they read both sides and compare. See [Code Generator](@/docs/generator.md#drift-guards).

The `generated/` subtree is never `pub` beyond the crate boundary. All public types
are flat-re-exported through `src/generated/v<version>/mod.rs`, which is then
re-exported from the version-gated module in `src/lib.rs` (e.g., `pub mod v202607`).

## MSRV Policy

- `rust-version = "1.88"` in `Cargo.toml`; CI runs `cargo check --all-features` on exactly
  that toolchain.
- The floor is set by the dependency tree (`time` requires 1.88); no feature raises it.
- A below-floor toolchain fails during dependency *resolution*. Pin the packages the error
  names with `cargo update <crate> --precise <version>`.
- Raising the floor is a **minor** version bump, never a patch.
