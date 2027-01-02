+++
title = "Ecosystem Integrations"
description = "Use BO4E types from Rust with schemars, utoipa (OpenAPI), databases such as sqlx, and proptest, and read amounts, prices and periods."
weight = 60
+++

Every integration is behind a feature gate. Where a plain string is enough — a
database column, a query parameter — none is needed: identifiers and enums convert
to and from their wire strings with the standard traits. There is no
framework-specific glue; see [Design Boundary](@/docs/architecture.md#design-boundary).

## schemars — JSON Schema Generation

**Feature flag:** `schemars`  
**Dependency:** `schemars = "1"`

Derives `JsonSchema` on all types. Without `versioned` that is the identifiers alone;
the same holds for `utoipa` below.

```sh
cargo add rubo4e --features versioned,schemars
```

```rust
use schemars::{schema_for, JsonSchema};

let schema = schema_for!(rubo4e::v202607::Vertrag);
let json = serde_json::to_string_pretty(&schema)?;
println!("{json}");
```

Identifier types appear as strings with a pattern, matching the wire format.

### The `Decimal` and `time` schema impls hang off `decimal` / `time`

The feature `decimal` turns on the schema of `Decimal` for schemars and utoipa, and
`time` that of its types. If your own crate derives `JsonSchema` over a `Decimal`,
turn it on yourself:

```toml
schemars = { version = "1", features = ["rust_decimal1"] }
```

## utoipa — OpenAPI Schema Derivation

**Feature flag:** `utoipa`  
**Dependency:** `utoipa = "5"`

Derives `ToSchema` on all BO, COM, enum, and identifier types.

```sh
cargo add rubo4e --features versioned,utoipa
```

```rust
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(components(schemas(rubo4e::v202607::Vertrag)))]
struct ApiDoc;

let openapi = ApiDoc::openapi();
```

Property names use German camelCase, as on the wire.

### Identifiers in the schema

Each identifier has a `pattern`, a German `description` and a valid `example`, the same
in JSON Schema and OpenAPI:

```json
{
  "type": "string",
  "pattern": "^[1-9][0-9]{10}$",
  "examples": ["41373559241"],
  "description": "11-stellige BDEW Marktlokations-ID: …"
}
```

The generated types carry BO4E's own descriptions.

## Storing values in a database

rubo4e depends on no database. Identifiers and enums are stored as their text, with any
driver; here with `sqlx`:

```rust
use rubo4e::current::Sparte;
use rubo4e::identifiers::MaloId;
use sqlx::Row as _;

// Write: the wire string.
sqlx::query("INSERT INTO malo (id, sparte) VALUES ($1, $2)")
    .bind(malo_id.as_ref())          // &str
    .bind(sparte.as_wire())          // &str
    .execute(&pool).await?;

// Read: parse, which validates exactly as the constructor does.
let id: MaloId = row.try_get::<&str, _>("id")?.parse()?;
let sparte: Sparte = row.try_get::<&str, _>("sparte")?.parse()?;   // strict

// Lenient, for rows a newer schema version may have written:
let sparte = Sparte::from_wire_lenient(row.try_get("sparte")?);   // Sparte::Unknown keeps the value
```

Reading an identifier back validates it, so a bad value in the table is an error.

An enum has two ways back. `parse()` accepts only what the schema defines, which suits a
column your application wrote. `from_wire_lenient` keeps an unknown value as `Unknown(…)`.

To keep a `CHECK (col IN (...))` constraint in step with an enum, generate or test
it from `VARIANTS` — see
[Schema Versioning](@/docs/versioning.md#what-pinning-does-and-does-not-buy-you) for a drift
guard that does exactly that.

## proptest — Property Testing

Generate the **base** of an identifier and let `from_base` add the check digit:

```rust
use proptest::prelude::*;
use rubo4e::identifiers::MaloId;

/// A valid 11-digit MaLo-ID: 10 base digits (the first is the Vergabestelle,
/// never `0`) plus the BDEW §8.1 check digit `from_base` computes.
fn valid_malo_id() -> impl Strategy<Value = String> {
    prop::string::string_regex("[1-9][0-9]{9}")
        .expect("MaLo base regex")
        .prop_map(|base| MaloId::from_base(&base).expect("valid base").to_string())
}

proptest! {
    #[test]
    fn my_service_handles_valid_malo(s in valid_malo_id()) {
        let malo = MaloId::new(&s).unwrap();
        let result = my_service.process_location(malo);
        prop_assert!(result.is_ok());
    }
}
```

`tests/proptest_roundtrips.rs` in the repository has a strategy for every identifier.

## Methods on generated types

These need `versioned`, plus `time` for dates and `decimal` for amounts.

### Amounts and invoices

```rust
use rubo4e::prelude::*;   // WertExt, PreisstaffelSliceExt

// Option<Betrag>, Option<Menge>, Option<Preis> → Option<Decimal>
let net  = position.gesamtpreis.wert();
let qty  = position.positions_menge.wert();
let unit = position.einzelpreis.wert();

// Rechnung
let net  = rechnung.gesamtnetto.wert();
let adv  = rechnung.vorauszahlungen_summe();   // None unless every prepayment has an amount
let due  = rechnung.faelligkeitsdatum_date();
for position in rechnung.positions() { /* … */ }

// Rechnungsposition: the delivery period is a Zeitraum like any other.
let in_period = position.lieferungszeitraum.as_ref()
    .is_some_and(|z| z.contains(date!(2026-10-01)));
```

`PreisstaffelSliceExt::select_for(value)` picks a price tier, including BO4E's rule
that a value between two tiers *"rutscht in die obere Zone"*.

### Periods and validity

```rust
use rubo4e::v202607::{Rechnung, Zeitraum};

// Rechnung: the closed billing period, as a RangeInclusive<Date>
// (`None` unless both dates of `rechnungsperiode` are present)
if let Some(period) = rechnung.billing_period() {
    println!("Invoice period: {} to {} inclusive", period.start(), period.end());
}

// Zeitraum — range accessors (every `gueltigkeit` field is a Zeitraum)
let z: Zeitraum = todo!();
let range   = z.as_inclusive_range();  // Option<RangeInclusive<Date>>  — both bounds stated
let bounds  = z.bounds();              // (Option<Date>, Option<Date>)  — either may be open
let days    = z.whole_days();          // Option<i64>                   — January is 31
let active  = z.contains(some_date);   // bool                          — end date included
let dauer   = z.dauer_parsed();        // Option<Result<time::Duration, _>>
```

**Interval conventions are not uniform in BO4E:**

| Kind | Interval |
|---|---|
| `date-time` pairs (`vertragsbeginn`/`vertragsende`, `von`/`bis`) | `[start, end)` |
| `Zeitraum`'s **date** pair | `[start, end]` — *"Enddatum … ist inklusiv"* |
| `Zeitraum`'s **time** pair and **instant** range | `[start, end)` |
| price-tier bounds (`staffelgrenzeVon`/`Bis`) | `[von, bis]`, plus the gap rule above |

`start == end` is a valid one-day `Zeitraum`.

### The three fields that stay `String`, and how to read them

No `time` type fits these values, so the field keeps the text and an accessor parses
it:

```rust
// `dauer` — an ISO 8601 duration, e.g. "P1DT30H4S"
let d: Option<Result<time::Duration, _>> = z.dauer_parsed();

// `startuhrzeit` / `enduhrzeit` — a time of day *with a UTC offset*
let start: Option<Result<(time::Time, Option<time::UtcOffset>), _>> = z.startuhrzeit_parsed();
let end = z.enduhrzeit_parsed();

// …and the same format on Umschaltzeit, the HT/NT switching time
let switch = umschaltzeit.umschaltzeit_parsed();
```

**`dauer_parsed()`** refuses `P1Y` and `P1M` (their length depends on a start date);
weeks and below are exact, and `P0Y0M0DT15M` is 15 minutes. See
[`iso8601_duration`](https://docs.rs/rubo4e/latest/rubo4e/iso8601_duration/).

**The time-of-day accessors** return the UTC offset as an `Option`, because BO4E does not
require one.
