+++
title = "Architecture"
description = "How the rubo4e crate is laid out: modules, the traits every generated BO4E type has, and what each Cargo feature enables."
weight = 10
+++


## Workspace layout

| Path | Holds |
|---|---|
| `src/generated/` | the BO4E types, written by the generator |
| `src/identifiers/` | one validated type per market identifier |
| `src/json/` | reading and writing documents |
| `src/validation/` | the rules behind `.validate()` |
| `src/timeseries/`, `src/units.rs` | totals, audits, registers, unit conversion |
| `src/lokationsbuendel/` | the EDI@Energy codelist and the bundle audit |
| `src/convenience.rs`, `src/zusatz_attribut.rs` | methods on generated types, namespaced attributes |
| `generator/` | the [code generator](@/docs/generator.md) and the pinned schema; not published |
| `tests/`, `fuzz/`, `benches/`, `examples/` | see [Testing](@/docs/testing.md) |

## From schema to your imports

Only the generator writes `src/generated/`. Its output is committed, so building
the crate does not need the generator, and a
[check](@/docs/generator.md#drift-guards) keeps it equal to the schema.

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

Every generated struct has the same traits, and so has every enum.

| | BO / COM structs | Enums |
|---|---|---|
| Always | `Debug`, `Clone`, `PartialEq`, `Default` | `Debug`, `Clone`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` |
| Without `json` | `Eq`, `Hash` | — |
| `versioned` | `Bo4eTyped` with `TYP` / `TYP_WIRE` / `SCHEMA_VERSION` / `SCHEMA_SERIES`, plus the `Bo4eObject` or `Bo4eComponent` marker, and `Bo4eStrict` | `Bo4eEnum`, `FromStr`, `Display`, `AsRef<str>`, `VARIANTS` / `COUNT` / `as_wire` / `from_wire` / `iter_known` |
| `json` | `Bo4eJsonExt`, `Bo4eExtensionData`, `Display` | — |
| `serde` | `Serialize`, `Deserialize` | `Serialize`, `Deserialize` |
| `builder` | `TypedBuilder` | — |
| `validate` | `garde::Validate` | — |
| `schemars` / `utoipa` | `JsonSchema` / `ToSchema` | `JsonSchema` / `ToSchema` |

**[`Bo4eTyped`]** carries `T::TYP`, `T::TYP_WIRE`, `T::SCHEMA_VERSION` and
`T::SCHEMA_SERIES` as constants, so generic code needs no value. It covers BOs and
COMs; `Bo4eObject` and `Bo4eComponent` narrow it to one kind. `ZusatzAttribut` has
no `_typ` in the schema and implements none of them.

These traits are not `dyn`-compatible. For a mixed collection use `AnyBo`, an enum
over every Geschäftsobjekt.

[`Bo4eTyped`]: https://docs.rs/rubo4e/latest/rubo4e/trait.Bo4eTyped.html

**`Eq` and `Hash` on structs** need `json` to be off, because with it a struct can
hold a `serde_json::Value`, which has neither.

**`Ord` on enums** is the order of the schema, with `Unknown` last. A release may
change that order, so do not store it.

## Feature Gate Reference

| Feature | Default | Dependency | Description |
|---------|---------|------------|-------------|
| `identifiers` | ✓ | — | Identifier newtypes with serde, without the versioned schema; implies `serde` |
| `serde` | ✓ (via `identifiers`) | `serde` | `Serialize`/`Deserialize` on all types |
| `json` | — | `serde_json`, `indexmap`, `serde_path_to_error` | `Bo4eJsonExt` (`from_json`, `to_json`, `to_json_canonical`), `Bo4eExtensions`; implies `versioned` |
| `time` | — | `time` | `OffsetDateTime` for date-time fields, `Date` for date fields; `rubo4e::offset_time`, `rubo4e::iso8601_duration` |
| `decimal` | — | `rust_decimal` | `Decimal` for monetary/quantity fields; without it they are `String` and still accept a JSON number; implies `serde` |
| `builder` | — | `typed-builder` | Typed builder derives on all BO/COM structs; implies `versioned` |
| `validate` | — | `garde` | `.validate()` on all structs, recursive; `rubo4e::validation` |
| `schemars` | — | `schemars` | `JsonSchema` on all types; implies `serde` |
| `utoipa` | — | `utoipa` | `ToSchema` derive on all types |
| `versioned` | — | — | The `v202607` and `current` modules; `rubo4e::convenience`, `strict`, `units`, `zusatz_attribut`, `LokationsbuendelExt`, and the `Bo4eEnum` / `Bo4eStrict` traits; implies `serde` |
| `versioned` + `time` | | | `rubo4e::timeseries`, and the `Zeitraum` / `Rechnung` accessors that return `time` types |
| `versioned` + `decimal` | | | `units` conversion arithmetic (`factor_to_base`, `conversion_factor`, `Menge::convert_to`); with `time`, series totals and register consumption |

`decimal` and `time` also enable the `JsonSchema` / `ToSchema` impls for their
types when `schemars` / `utoipa` are on — see
[Ecosystem](@/docs/ecosystem.md#the-decimal-and-time-schema-impls-hang-off-decimal-time).

## Design Boundary

rubo4e provides types and domain logic. It has no HTTP handlers, no database
integration and nothing tied to a framework. [Ecosystem](@/docs/ecosystem.md)
shows how to combine it with yours.

## MSRV Policy

The minimum supported Rust version is 1.88, set by the `time` crate and checked in
CI. Raising it is a minor version bump, never a patch. On an older toolchain Cargo
fails while resolving dependencies.
