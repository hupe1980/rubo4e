+++
title = "Validation"
description = "Validate BO4E documents in Rust: what .validate() checks and quotes from the schema, opt-in quality rules, and Validated<T> as a proof."
weight = 40
+++

| Question | Answer |
|---|---|
| Is this ID well-formed? | its type: a `MaloId` with a wrong check digit cannot exist |
| Does the document keep the rules BO4E states? | `.validate()` |
| Does it use a **value** BO4E does not define? | [`ensure_known_enums()`](@/docs/serialization.md#strict-enums) |
| Does it use a **field** BO4E does not define? | [`ensure_no_extension_data()`](@/docs/serialization.md#a-decode-does-not-validate-field-names) |

The first needs no feature; see [Identifiers](@/docs/identifiers.md). The rest of this
page is about `.validate()`, which needs the feature `validate` and comes from the
[`garde`](https://docs.rs/garde) crate.

```rust
use rubo4e::prelude::*;
use rubo4e::validation::report_errors;

if let Err(report) = kosten.validate() {
    for failure in report_errors(&report) {
        // kostenbloecke[0].kostenpositionen[0]: price (2) * quantity (3) is 6 …
        eprintln!("{}: {}", failure.path, failure.message);
    }
}
```

One call checks the value and every BO and COM inside it, and reports every failure
with its path.

BO4E declares almost every field optional. A missing field is therefore not a
failure, and a valid document may still lack what your process needs.

## `Validated<T>`

The type proves that the rules hold:

```rust
use rubo4e::validation::Validated;

let vertrag: Validated<Vertrag> = Validated::new(vertrag)?;
let inner: Vertrag = vertrag.into_inner();
```

`Deserialize` runs the rules too, so a request handler can take one as its body:

```rust
async fn create(
    axum::Json(body): axum::Json<Validated<Marktlokation>>,
) -> Result<StatusCode, AppError> {
    persist(body.into_inner()).await?;
    Ok(StatusCode::CREATED)
}
```

There the report arrives as the text of the deserialization error. To get one entry
per field, decode the plain type and call `.validate()`.

## Rules

Every rule rests on a sentence of the schema, and a test looks each quoted
sentence up in the committed snapshot. A rule fires only on values that are
there. Rules on dates need the `time` feature and rules on amounts need
`decimal`; without them the fields are strings and the rule is not compiled.

Each rule reports on its own, so one call finds every defect. No document makes
validation panic: an amount too large to add or multiply is a failure.

### Ortsangabe

**`Marktlokation`, `Messlokation`**: at most one of `lokationsadresse` /
`messadresse`, `geoadresse` and `katasterinformation`.

The schema calls them alternatives: *"Alternativ zu einer postalischen Adresse
kann hier ein Ort mittels Geokoordinaten angegeben werden"*.

None at all conforms. BO4E has no reference type, so a location referenced from
a `Rechnung` or a `Vertrag` is a full `Marktlokation` carrying little more than
its ID.

### Order of bounds

| Type | Rule |
|---|---|
| `Vertrag`, `Buendelvertrag` | `vertragsbeginn` ≤ `vertragsende` |
| `Vertragsteil` | `vertragsteilbeginn` ≤ `vertragsteilende` |
| `Kostenposition`, `Fremdkostenposition` | `von` ≤ `bis` |
| `Zeitraum` with all four date and time fields | start instant ≤ end instant |
| `Zeitraum` otherwise | `startdatum` ≤ `enddatum` |

Two pairs of quantities have a lower and an upper bound as well:

| Type | Rule |
|---|---|
| `Vertragsteil` | `minimaleAbnahmemenge` ≤ `maximaleAbnahmemenge`, units converted |
| `Preisstaffel` | `staffelgrenzeVon` ≤ `staffelgrenzeBis` |

Equal values pass everywhere. For a pair of dates, both *"inklusiv"*, they mean
one day. For a pair of instants, whose end is *"exklusiv"*, they mean an empty
period, such as a contract cancelled before it began; the text does not rule that
out.

Instants are compared as instants. 00:30+01:00 on 1 January to 23:45Z on
31 December is a quarter of an hour, although the dates run backwards.

A `Zeitraum` must also state something: one that is completely empty fails. An
unparsable `startuhrzeit` is not reported, because the schema states no rule
about it; read it through `startuhrzeit_parsed()`.

### Price times quantity

| Type | Amount | Schema text |
|---|---|---|
| `Kostenposition`, `Fremdkostenposition` | `betragKostenposition` | *"<Menge * Einzelpreis>"* |
| `Angebotsposition` | `positionskosten` | *"Kosten (positionspreis * positionsmenge)"* |
| `Rechnungsposition` | `gesamtpreis` | *"einzelpreis * positionsMenge * (Faktor aus zeitbezogeneMenge)"* |

Units count. The schema's own example, 3,660 kWh at 5.8200 ct/kWh, is 213.01 €:
the price is converted from cents, and the quantity into the price's
`bezugswert`.

A position is **not** checked when the document leaves the product open:

- the price has no `einheit`, so euros and cents cannot be told apart;
- the amount is in another currency than euro;
- `bezugswert` and the quantity's unit do not convert, or only one is stated;
- it is time-based (`zeitmenge`, `zeitbezogeneMenge` or `zeiteinheit`), because
  the factor depends on how days and months are counted.

### Sums

| Type | Total | Parts | Schema text |
|---|---|---|---|
| `Rechnung` | `gesamtbrutto` | `gesamtnetto`, `gesamtsteuer` | *"Die Summe aus Netto- und Steuerbetrag"* |
| `Rechnung` | `gesamtsteuer` | `steuerbetraege` | *"die Summe dieser Beträge ergibt den Wert für gesamtsteuer"* |
| `Kostenblock`, `Fremdkostenblock` | `summeKostenblock` | `kostenpositionen` | *"Die Summe aller Kostenpositionen dieses Blocks"* |
| `Fremdkosten` | `summeKosten` | `kostenbloecke` | *"Die Gesamtsumme über alle Kostenblöcke und -positionen"* |
| `Angebotsvariante` | `gesamtkosten` | `teile` | *"Aufsummierte Kosten aller Angebotsteile"* |
| `Angebotsvariante` | `gesamtmenge` | `teile` | *"Aufsummierte Wirkarbeitsmenge aller Angebotsteile"* |

A sum is checked only when the total and **every** part state an amount; a list
with one omitted is incomplete, not wrong. The total and its parts must share a
currency. Amounts outside the sum may have another. Quantities are converted into
the unit of the total, and not checked when one does not convert.

### Rounding

An amount may be rounded to the **smallest unit of its currency**, whichever way
halves go: a product of 947.5719 € may be stated as 947.57. The unit is the cent for
the euro and for an amount without a currency, the whole yen, and a thousandth of a
Kuwaiti dinar.

Trailing zeros carry no meaning. `300`, `300.0` and `300.00` are one amount, and all of
them contradict a sum of 299.60. Decimals beyond the cent do: 11.906 contradicts a sum
of 11.905.

### Stornorechnung

A `Rechnung` with `istStorno: true` must state `originalRechnungsnummer`:
*"im Falle "true" findet sich im Attribut "originalrechnungsnummer" die Nummer
der Originalrechnung"*.

### Price positions of a tariff

Within one `Tarifpreiszeitscheibe`, no two price positions share an `_id`, since
`idReferenz` points at it. A `RelativePreisposition` does not point at itself:
*"Referenziert auf eine andere Preisposition"*.

### Not checked

- **`zuZahlen`**: its formula subtracts a `rabattBrutto` that v202607 does not
  have. Read `zu_zahlen.wert()` and check it against your own books.
- **`rabattNetto`**: the schema does not say whether `gesamtnetto` is before or after
  it, and defines `gesamtbrutto` without it.
- **`Kosten.summeKosten`**: a list whose entries the schema does not explain.
- **`dynamischePreispositionQuelle`**: to be set exactly for dynamic tariffs, but
  no field says whether a tariff is one.

## Quality rules

Checks that are useful but not stated by BO4E are functions in
`rubo4e::validation::current::quality`. `.validate()` never runs them.

| Function | Rule | Why it is not conformance |
|---|---|---|
| `bilanzierung_dates_are_ordered` | `bilanzierungsbeginn` ≤ `bilanzierungsende` | the schema describes neither field |
| `rechnung_netto_matches_positions` | `gesamtnetto` is the sum of the positions' `gesamtpreis` | the schema never calls `gesamtpreis` net |
| `rechnung_steuer_matches_positions` | `gesamtsteuer` is the sum of the positions' taxes | tax computed per rate differs from the per-line sum by rounding |
| `rechnung_totals_are_complete` | all three of `gesamtnetto` / `gesamtsteuer` / `gesamtbrutto`, or none | BO4E marks none of them `required` and says nothing about stating them together |

```rust
use rubo4e::validation::current::quality;

rechnung.validate()?;                                        // BO4E's rules
if let Err(e) = quality::rechnung_totals_are_complete(&rechnung) {
    eprintln!("warning: {e}");
}
```

Gaps and overlaps in a load profile are a matter of quality as well; see
[`audit()`](@/docs/timeseries.md#audit-is-not-validate).

`validation::current` follows [`rubo4e::current`](@/docs/versioning.md#rubo4e-current-moving-alias);
`validation::v202607` stays on that series.
