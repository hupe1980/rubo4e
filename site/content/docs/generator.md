+++
title = "Code Generator"
description = "How rubo4e turns the official BO4E JSON Schema into Rust types: type inference, naming, and the checks that keep the code equal to the schema."
weight = 70
+++

The generator (`generator/`) reads a pinned release of the BO4E JSON Schema and
writes `src/generated/`. Its output is committed, and [checks](#drift-guards) keep it
equal to the schema. The generator itself is not published.

## Running the Generator

```bash
just generate
```

It reads `generator/schemas/<tag>/`, writes `src/generated/<series>/` and formats the
result. It makes no network request and touches nothing outside `src/generated/`. To
move to another BO4E release, see
[Schema Versioning](@/docs/versioning.md#upgrading-within-a-series). When you review
the diff:

- a removed field or type that hand-written code uses is a compile error;
- a new field that holds an identifier needs an entry in
  `generator/src/inference.rs`.

## How it works

| Step | File |
|---|---|
| JSON Schema → syntax tree | `parser.rs` |
| `(struct, field)` → identifier type | `inference.rs` |
| wire value → Rust name | `naming.rs` |
| syntax tree → Rust source | `emitter.rs` |

A `$ref` resolves within the same snapshot. A property without one concrete shape
(an `anyOf` with several types, a bare `object`) becomes a `serde_json::Value`.

### Unknown constructs stop the run

The parser knows the keywords, types and formats BO4E uses. Anything else, such as
`maxItems`, an inline `enum` or `"format": "duration"`, fails generation with the name
of the property, because ignoring it would generate a type that disagrees with the
schema.

### Required fields and defaults

Every field is an `Option`, because every property of the schema, `required` or
not, may be `null`. A `required` one is written even when it is empty. Where the
schema states a default other than `null`, as `Adresse.landescode` does with `DE`,
a missing field reads as that default and an explicit `null` is kept.

### Metadata comes from the schema

`_typ` and `_version` are read from each schema file, not derived from the type name
or the release tag:

| Field | Source | Example |
|---|---|---|
| `_typ` | the property's `const`, falling back to its `default` | `"MARKTLOKATION"` |
| `_version` | the property's `default` | `"202607.1.0"` |

### Enum names

BO4E's `SCREAMING_SNAKE_CASE` becomes `CamelCase`. An underscore between two digits
stays, because without it two values would become one:

```text
LEISTUNG_PAUSCHAL   → LeistungPauschal
MESSPREIS_G2_5      → MesspreisG2_5      (meter size G 2.5)
MESSPREIS_G25       → MesspreisG25       (meter size G 25)
```

Two values that would still get one name fail generation.

## Semantic Field Typing

BO4E declares every identifier as a plain string. A table in
`generator/src/inference.rs` turns `Marktlokation.marktlokationsId` into a `MaloId`
that verifies its check digit. Four rules decide what goes in:

1. **The key is `(struct, field)`**, never the name alone, because BO4E reuses names:
   `Marktlokation.marktgebiet` is *"Code vom EIC"*, while
   `MarktgebietInfo.marktgebiet` is *"Der Name des Marktgebietes"*.
2. **The schema wins.** Only a plain `"string"` can be typed. A `$ref`, a `"format"`
   or a `"number"` decides the type itself.
3. **The description must name the identifier**, such as "EIC-Nummer". A
   *"Codenummer (z.B. BDEW-Codenummer)"* may be something else and stays a `String`.
4. **A wrong value must not cost the whole document.** A type that refuses a value
   makes the object around it unreadable.

Rule 4 keeps two groups of fields as `String`, each with an accessor that checks on
demand:

| Field | Why | Accessor |
|---|---|---|
| `Zahlungsinformation.iban`, `.bic` | invoices carry masked IBANs such as `DE89 **** **** 3000` | `iban_checked()`, `bic_checked()` |
| `lokationsbuendelcode`, `lokationsbuendelObjektcode` | one mistyped code would lose the whole location | `lokationsbuendel_objektcode()`, `objektrolle()` |

`Bilanzierung.bilanzkreis` stays a `String` too: the schema does not describe it, and
gas balance groups (`THE0BFH…`) are not EICs. `bilanzkreis_checked()` reads an
electricity one.

### Typed fields

| Rust type | Fields |
|---|---|
| `MaloId` | `Marktlokation`, `Bilanzierung`, `Ausschreibungsdetail` — `marktlokationsId` |
| `MeloId` / `NeloId` | `Messlokation.messlokationsId`, `Netzlokation.netzlokationsId` |
| `SrId` / `TrId` | `SteuerbareRessource.steuerbareRessourceId`, `TechnischeRessource.technischeRessourceId`, `TechnischeRessource.zugeordneteSteuerbareRessourceId` |
| `MaloId` / `MeloId` (references) | `TechnischeRessource.zugeordneteMarktlokationId`, `TechnischeRessource.vorgelagerteMesslokationId` |
| `EicCode` | `Marktlokation.marktgebiet`, `Marktlokation.regelzone`, `StandorteigenschaftenStrom.regelzoneEic`, `Fremdkostenposition.gebietcodeEic` |
| `BilanzierungsgebietId` | `StandorteigenschaftenStrom.bilanzierungsgebietEic` |
| `MarktpartnerId` | `Marktteilnehmer.rollencodenummer` and the six `*Codenr` / `*Codenummer` fields |
| `ObisCode` | `Energiemenge`, `Lastgang`, `Zaehlwerk` — `obisKennzahl`; `Netzlokation.obiskennzahl` (upstream spells it with a lower-case `k`) |

### Adding an entry

Add the pair to `FIELD_TYPES` in `generator/src/inference.rs`, and the type to
`src/identifiers/` if it is new. Generator tests check that every entry names a
property that exists and is a plain string. If rule 4 speaks against the entry, add a
`*_checked()` accessor instead.

## Drift guards

CI runs all of these:

| Guard | Where | Catches |
|---|---|---|
| Regenerate-and-diff | `just check-docs-drift` | any stale generated file |
| Schema ↔ module coverage | `tests/generated_contract.rs` | a schema with no module, or a module with no schema |
| `_typ` / `_version` stamping | `tests/generated_contract.rs` | metadata that disagrees with the schema |
| Variant injectivity | `tests/generated_contract.rs` | two wire values collapsing onto one Rust variant |
| Enum `FromStr` coverage | `tests/enum_from_str.rs` | an enum without `FromStr`, or one that accepts what `from_wire` rejects |
| Prelude completeness | `tests/prelude_surface.rs` | an identifier type the prelude forgot to re-export |
| `Borrow<str>` contract | `tests/prelude_surface.rs` | an identifier whose `Hash` or `Ord` differs from its text, so a lookup by `&str` misses |
| Field-typing table | `generator/tests/round_trip.rs` | a dead entry, or one overriding a type the schema states |
| Emitter snapshot | `generator/tests/round_trip.rs` | any change to emitted shape, as a reviewable diff |
