# rubo4e

[BO4E](https://www.bo4e.de/) for Rust: the data model the German energy industry uses
to exchange contracts, market and metering locations, invoices and time series.

The types are generated from the official JSON Schema. rubo4e adds what the schema
cannot express: market identifiers that verify their own check digits, the rules
BO4E states in prose, and time-series totals. It reads what BO4E-python, go-bo4e and
BO4E-dotnet write.

[![Crates.io](https://img.shields.io/crates/v/rubo4e.svg)](https://crates.io/crates/rubo4e)
[![Docs](https://img.shields.io/badge/docs-hupe1980.github.io%2Frubo4e-blue.svg)](https://hupe1980.github.io/rubo4e)
[![API](https://img.shields.io/badge/api-docs.rs-blue.svg)](https://docs.rs/rubo4e)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)

> **Independent implementation.** Not affiliated with or endorsed by the BO4E
> project or BDEW; the reference implementation is
> [BO4E-python](https://github.com/bo4e/BO4E-python).

## Features

- **Generated types** for every BO, COM and enum of BO4E v202607.1.0
- **Checked identifiers**: MaLo-ID, MeLo-ID, NeLo-ID, EIC, OBIS, Marktpartner-ID, IBAN and more
- **JSON** with limits for untrusted input, errors that name the field, and canonical output
- **Strict checks** for values and fields BO4E does not define
- **Validation** of the rules the BO4E schema states
- **Time series**: audit and totals, kW to kWh, days of 23 and 25 hours, meter registers
- **Lokationsbündel** codelist, and namespaced `ZusatzAttribut`s
- Optional **builders**, **JSON Schema** (`schemars`) and **OpenAPI** (`utoipa`)

## Installation

```sh
cargo add rubo4e                                               # identifier types only
cargo add rubo4e --features versioned,json,time,decimal        # the usual application setup
cargo add rubo4e --features builder,json,validate              # the Quick Start below
```

| Feature       | Default | Description |
|---------------|:-------:|-------------|
| `identifiers` | ✓       | Identifier types (`MaloId`, `EicCode`, `ObisCode`, …), implies `serde` |
| `serde`       | ✓       | Serde derives |
| `versioned`   |         | Generated schema modules (`v202607`, `current`) and the helpers on them |
| `json`        |         | `Bo4eJsonExt` (`from_json`, `to_json`, `to_json_canonical`) and the extension-data map, implies `versioned` |
| `time`        |         | `time::Date` / `OffsetDateTime` instead of strings |
| `decimal`     |         | `rust_decimal::Decimal` instead of strings for amounts and quantities, implies `serde` |
| `builder`     |         | `typed-builder` derives on all BO/COM structs, implies `versioned` |
| `validate`    |         | `.validate()` on the generated types, with `versioned` |
| `schemars`    |         | `JsonSchema` derives; on the generated types with `versioned` |
| `utoipa`      |         | `ToSchema` derives; on the generated types with `versioned` |

See [Architecture](https://hupe1980.github.io/rubo4e/docs/architecture/#feature-gate-reference)
for what each feature enables in detail.

## Quick Start

```rust
use rubo4e::prelude::*;          // identifiers, Validate, Bo4eJsonExt, …
use rubo4e::v202607::{Vertrag, Sparte};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Typed builder (`builder`). BO4E fields are schema-optional, so omitted ones are None.
    let vertrag = Vertrag::builder()
        .sparte(Sparte::Strom)
        .beschreibung("Jahresvertrag Strom".to_string())
        .vertragsnummer("VN-2026-001".to_string())
        .build();

    // Recursive struct validation (`validate`); no direct garde dependency needed.
    vertrag.validate()?;

    // The BO4E wire format (`json`).
    let json = vertrag.to_json()?;
    println!("{json}");

    Ok(())
}
```

## Identifiers

An identifier that exists is valid.

```rust
use rubo4e::prelude::*;

let malo = MaloId::from_base("4137355924")?;          // check digit computed: "41373559241"
assert!(MaloId::new("41373559242").is_err());          // wrong check digit

let nelo = NeloId::from_base("E000000001")?;           // §8.2 family: "E0000000019"
assert!(NeloId::new("D0000000010").is_err());          // Codetyp D is a TrId

let bk = BilanzkreisId::new("11YBK-BEISPIEL-1")?;      // EIC type X or Y (Y since 2018)
assert!(BilanzierungsgebietId::new("11XSUEDWESTSTRO8").is_err());   // needs Y (area)

assert_eq!(ObisCode::new("01-00:01.08.00")?.as_str(), "1-0:1.8.0"); // canonical form

let mp = MarktpartnerId::new("9900357000003")?;
assert_eq!(mp.authority().nad_agency_code(), "293");   // EDIFACT NAD DE3055
```

All types, formats and check-digit procedures:
[Identifiers](https://hupe1980.github.io/rubo4e/docs/identifiers/).

## Strict decoding

A value or field from a newer schema is kept and written back. Where that is wrong, ask:

```rust
use rubo4e::{json::Bo4eExtensions, Bo4eStrict};

melo.ensure_known_enums()?;           // unknown values, e.g. `geraete[1].geraetetyp`
kosten.ensure_no_extension_data()?;   // unknown or misspelled fields, with their paths
```

Details: [Serialization](https://hupe1980.github.io/rubo4e/docs/serialization/#a-decode-does-not-validate-field-names).

## JSON

```rust
use rubo4e::json::{Bo4eJsonExt, JsonOptions};

// Limits on size, depth and number of containers apply while reading.
let malo = Marktlokation::from_json(&body)?;

// An error names the field: `netzebene: …`, with line and column.
let options = JsonOptions::new().max_bytes(64 * 1024).deny_unknown_fields(true);
let malo = Marktlokation::from_json_with(&body, &options)?;

let json      = malo.to_json()?;
let canonical = malo.to_json_canonical()?;   // recursively sorted keys, for hashing/signing
```

Amounts are written as JSON strings (`"119.00"`), like BO4E-python; JSON numbers are
read too. See
[Serialization](https://hupe1980.github.io/rubo4e/docs/serialization/).

## Validation

```rust
use rubo4e::prelude::*;

malo.validate()?;                                           // recursive, reports paths
let valid: Validated<Marktlokation> = serde_json::from_str(&body)?;   // validates on decode
```

`.validate()` checks what the BO4E schema states: order of dates, line totals, sums.
BO4E marks almost every field optional, so a missing one is not a failure. See
[Validation](https://hupe1980.github.io/rubo4e/docs/validation/).

## Status

Released and in use, and before 1.0: a minor release may change the API, as the
[changelog](CHANGELOG.md) states.

**Proven**, by tests that run on every change:

- Output of BO4E-python, go-bo4e and BO4E-dotnet is read, with a pinned result for
  each document.
- BO4E-python reads every type as rubo4e writes it, and finds the same values.
- Unknown fields and enum values are written back unchanged.
- Every rule of `.validate()` quotes a sentence that is in the schema.
- Every accepted identifier matches the pattern published for it.

**Not proven:**

- That go-bo4e or BO4E-dotnet read what rubo4e writes. Both implement an older model
  than the published schema.
- A second schema series next to `v202607`. BO4E has not published one.

## Schema versions

| Module    | Built from  |
|-----------|-------------|
| `v202607` | v202607.1.0 |

```rust
use rubo4e::v202607::Marktlokation;  // a fixed series
use rubo4e::current::Marktlokation;  // the newest series — moves with crate updates
```

See [Schema Versioning](https://hupe1980.github.io/rubo4e/docs/versioning/) for what
each of them guarantees.

## Documentation

[API reference](https://docs.rs/rubo4e) · [Changelog](CHANGELOG.md) · Guides:

| Guide | Covers |
|---|---|
| [Architecture](https://hupe1980.github.io/rubo4e/docs/architecture/) | Layout, generated-type traits, feature gates |
| [Identifiers](https://hupe1980.github.io/rubo4e/docs/identifiers/) | Every identifier type and its check-digit procedure |
| [Lokationsbündel](https://hupe1980.github.io/rubo4e/docs/lokationsbuendel/) | The EDI@Energy codelist and `audit_buendel()` |
| [Serialization](https://hupe1980.github.io/rubo4e/docs/serialization/) | Reading and writing JSON, limits, strict decoding, extension data, `ZusatzAttribut` namespaces |
| [Validation](https://hupe1980.github.io/rubo4e/docs/validation/) | Constructor checks, `garde` rules, `Validated<T>` |
| [Time Series & Units](https://hupe1980.github.io/rubo4e/docs/timeseries/) | Interval and register series, `Zeitraum` modes, unit dimensions |
| [Beyond the Schema](https://hupe1980.github.io/rubo4e/docs/beyond-the-schema/) | Market rules BO4E does not model, BK6-20-160 Modell 2 |
| [Schema Versioning](https://hupe1980.github.io/rubo4e/docs/versioning/) | Version modules, `current`, upgrading |
| [Ecosystem](https://hupe1980.github.io/rubo4e/docs/ecosystem/) | schemars, utoipa, databases, proptest, convenience accessors |
| [Code Generator](https://hupe1980.github.io/rubo4e/docs/generator/) | How generation works and how to re-run it |
| [Testing](https://hupe1980.github.io/rubo4e/docs/testing/) | The test layers and how to run each |

## MSRV

The minimum supported Rust version is **1.88**. Raising it is a minor version bump.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT),
at your option.
