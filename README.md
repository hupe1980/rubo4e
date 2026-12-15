# rubo4e

Rust implementation of [BO4E](https://www.bo4e.de/) — *Geschäftsobjekte für die
Energiewirtschaft*, the object model the German energy industry uses to exchange
contracts, metering points, invoices, and the parties involved.

`rubo4e` generates the full object model from the official JSON Schema, then adds
what the schema cannot express: market identifiers that verify their own BDEW
check digits, enums you can parse strictly at an ingest boundary, and JSON that
reads what BO4E-python and go-bo4e write and writes what BO4E-python does.

[![Crates.io](https://img.shields.io/crates/v/rubo4e.svg)](https://crates.io/crates/rubo4e)
[![Docs](https://img.shields.io/badge/docs-hupe1980.github.io%2Frubo4e-blue.svg)](https://hupe1980.github.io/rubo4e)
[![API](https://img.shields.io/badge/api-docs.rs-blue.svg)](https://docs.rs/rubo4e)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](https://www.rust-lang.org/)

> **Independent implementation.** Not affiliated with or endorsed by the BO4E
> project or BDEW; the reference implementation is
> [BO4E-python](https://github.com/bo4e/BO4E-python).

## Features

- **Generated types** for every BO, COM and enum, from a committed schema snapshot (`v202607.1.0`)
- **Validated identifiers** — `MaloId`, `MeloId`, `NeloId`, `EicCode`, `ObisCode`, `MarktpartnerId`, the Redispatch 2.0 IDs, `Iban` / `Bic`, … with spec-accurate check digits
- **Strict where it matters** — lenient decoding by default; `from_wire` / `FromStr`, `ensure_known_enums()` and `ensure_no_extension_data()` reject out-of-schema values and fields, with JSON paths
- **German / canonical JSON** — BO4E wire format, unknown fields preserved, hardened parsing for untrusted input
- **Validation** — constructor checks, plus recursive `garde` rules that trace to the BO4E schema
- **Time series and units** — coverage audit for `Lastgang` / `Zeitreihe`, kW → kWh integration, register consumption, unit dimensions
- **Domain helpers** — the Lokationsbündel codelist, namespaced `ZusatzAttribut`s, billing-period and invoice accessors
- **Typed builders, JSON Schema (`schemars`), OpenAPI (`utoipa`)** — all optional

## Installation

```sh
cargo add rubo4e                                               # identifier types only
cargo add rubo4e --features versioned,json,time,decimal        # the usual application setup
```

| Feature       | Default | Description |
|---------------|:-------:|-------------|
| `identifiers` | ✓       | Identifier types (`MaloId`, `EicCode`, `ObisCode`, …), implies `serde` |
| `serde`       | ✓       | Serde derives |
| `versioned`   |         | Generated schema modules (`v202607`, `current`) and the helpers on them |
| `json`        |         | `serde_json` helpers (`to_json_german()`, hardened readers, …) and the extension-data map |
| `time`        |         | `time::Date` / `OffsetDateTime` instead of strings |
| `decimal`     |         | `rust_decimal::Decimal` instead of strings for amounts and quantities, implies `serde` |
| `builder`     |         | `typed-builder` derives on all BO/COM structs, implies `versioned` |
| `validate`    |         | `garde` validation |
| `schemars`    |         | `JsonSchema` derives |
| `utoipa`      |         | `ToSchema` derives |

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

    // German camelCase JSON — the BO4E wire format (`json`).
    let json = vertrag.to_json_german()?;
    println!("{json}");

    Ok(())
}
```

## Identifiers

Every identifier validates at construction; there are no panicking constructors.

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
assert_eq!(mp.nad_agency_code(), "293");               // EDIFACT NAD DE3055
```

All types, formats and check-digit procedures:
[Identifiers](https://hupe1980.github.io/rubo4e/docs/identifiers/).

## Strict decoding

Every generated enum has an `Unknown` catch-all, so a lenient decode never fails
on a value from a newer schema. Where that is wrong, ask:

```rust
use rubo4e::{Bo4eEnum, Bo4eStrict, current::{Netzlokation, Zaehlertyp}};

assert!(Zaehlertyp::from_wire("LFG").is_err());           // strict, also via `str::parse`
let nelo: Netzlokation = serde_json::from_value(body)?;   // lenient
nelo.ensure_known_enums()?;                               // Err lists e.g. ["zaehler[1].zaehlertyp"]
```

A decode does **not** validate field names either: a misspelled key lands in
`_additional` and the field reads back as `None`.

```rust
use rubo4e::json::Bo4eExtensions;

let body = serde_json::json!({
    "_typ": "KOSTEN",
    "kostenbloecke": [{ "kostenblockBEZEICHNUNG": "x" }]   // misspelled
});
let kosten: Kosten = serde_json::from_value(body.clone())?;   // cannot fail
assert_eq!(kosten.extension_paths(), ["kostenbloecke[0].kostenblockBEZEICHNUNG"]);
kosten.ensure_no_extension_data()?;                           // Err(UnknownFieldError { paths })
```

Details: [Serialization](https://hupe1980.github.io/rubo4e/docs/serialization/#a-decode-does-not-validate-field-names).

## JSON

```rust
use rubo4e::json::{Bo4eJsonExt, JsonParseLimits};

let german    = malo.to_json_german()?;      // BO4E wire format
let canonical = malo.to_json_canonical()?;   // recursively sorted keys, for hashing/signing

// Untrusted input: payload size, depth and extension-data budgets enforced while parsing.
let malo = Marktlokation::from_json_german_hardened(&body, JsonParseLimits::untrusted_defaults())?;
```

Unknown fields survive a round trip. Decimal amounts are written as JSON strings
(`"119.00"`) like BO4E-python; JSON numbers are read too. See
[Serialization](https://hupe1980.github.io/rubo4e/docs/serialization/).

## Validation

```rust
use rubo4e::prelude::*;

malo.validate()?;                                           // recursive, reports paths
let valid: Validated<Marktlokation> = serde_json::from_str(&body)?;   // validates on decode
```

`.validate()` runs only rules stated in the BO4E schema (Ortsangabe exclusivity,
date ordering, invoice totals, line totals). BO4E marks almost every field
optional, so presence is not checked. See
[Validation](https://hupe1980.github.io/rubo4e/docs/validation/).

## Schema versions

| Module    | Built from  |
|-----------|-------------|
| `v202607` | v202607.1.0 |

```rust
use rubo4e::v202607::Marktlokation;  // a fixed series
use rubo4e::current::Marktlokation;  // the newest series — moves with crate updates
```

Dispatch on the series (`"202607"`), not the full `_version` (`"202607.1.0"`):
BO4E ships patch releases inside a series. The module path pins the series, not
enum membership — pin the crate version for that. See
[Schema Versioning](https://hupe1980.github.io/rubo4e/docs/versioning/) and the
[CHANGELOG](CHANGELOG.md) for upgrade notes.

## Documentation

- **[hupe1980.github.io/rubo4e](https://hupe1980.github.io/rubo4e)** — guides
- **[docs.rs/rubo4e](https://docs.rs/rubo4e)** — API reference
- **[CHANGELOG](CHANGELOG.md)** — release history and upgrade notes

| Guide | Covers |
|---|---|
| [Architecture](https://hupe1980.github.io/rubo4e/docs/architecture/) | Layout, generated-type traits, feature gates |
| [Identifiers](https://hupe1980.github.io/rubo4e/docs/identifiers/) | Every identifier type and its check-digit procedure |
| [Lokationsbündel](https://hupe1980.github.io/rubo4e/docs/lokationsbuendel/) | The EDI@Energy codelist and `audit_buendel()` |
| [Serialization](https://hupe1980.github.io/rubo4e/docs/serialization/) | JSON modes, strict decoding, extension data, hardened parsing, `ZusatzAttribut` namespaces |
| [Validation](https://hupe1980.github.io/rubo4e/docs/validation/) | Constructor checks, `garde` rules, `Validated<T>` |
| [Time Series & Units](https://hupe1980.github.io/rubo4e/docs/timeseries/) | Interval and register series, `Zeitraum` modes, unit dimensions |
| [Beyond the Schema](https://hupe1980.github.io/rubo4e/docs/beyond-the-schema/) | Market rules BO4E does not model, BK6-20-160 Modell 2 |
| [Schema Versioning](https://hupe1980.github.io/rubo4e/docs/versioning/) | Version modules, `current`, upgrading |
| [Ecosystem](https://hupe1980.github.io/rubo4e/docs/ecosystem/) | schemars, utoipa, databases, proptest, convenience accessors |
| [Code Generator](https://hupe1980.github.io/rubo4e/docs/generator/) | How generation works and how to re-run it |
| [Testing](https://hupe1980.github.io/rubo4e/docs/testing/) | The test layers and how to run each |

## MSRV

The minimum supported Rust version is **1.88** (set by `time`), declared as
`rust-version` and checked in CI. Raising it is a minor version bump. Below the
floor, Cargo fails at dependency resolution; pin the offending crates with
`cargo update <crate> --precise <version>` or use the MSRV-aware resolver.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT License](LICENSE-MIT),
at your option.
