# Changelog

All notable changes to `rubo4e` are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Each release that changes schema-derived enum membership or codelist coverage
also carries a **Schema deltas** section (see [Versioning](https://hupe1980.github.io/rubo4e/docs/versioning/))
so downstream guards (SQL `CHECK` lists, variant-count assertions, coverage
tests) can be updated deliberately instead of discovering drift at runtime.

## [0.18.0] — 2027-01-02

A wrong total is found however it is written, and limits, amounts and checks hold in
every build. Changes that alter what a program does without a compile error are marked
**silent**.

### Security

- **silent** `from_json` also limits the entries of all objects and arrays
  (`JsonOptions::max_values`, 1 000 000). A 16 MB array of zeros used to take 537 MB.
- **silent** The default nesting limit is 64 levels (was 128). A document under 2 KB
  could overflow the 2 MB stack of a thread in a debug build.
- `StrictError` and `UnknownFieldError` show 20 findings in their message. The error
  still holds all of them.
- A field name chosen by the sender is escaped in paths, so it cannot start a new line
  in a log.

### Validation

Every change here is **silent**.

- Totals and products are compared to the smallest unit of their currency. A total of
  `300` accepted parts of 299.60, because it was compared at the decimals it states, and
  a JSON number loses trailing zeros. `300`, `300.0` and `300.00` now give the same
  answer. This affects `.validate()` and the quality rules.
- New rules: `gesamtkosten` and `gesamtmenge` of an `Angebotsvariante` are the sums of
  its `teile`; `minimaleAbnahmemenge` and `staffelgrenzeVon` are not above their upper
  bound; a `RelativePreisposition` does not refer to itself.
- `quality::rechnung_netto_matches_positions` and `rechnung_steuer_matches_positions` no
  longer skip an invoice for an empty `teilrechnungen` or a discount of zero.

### JSON

- **silent** Amounts are written as strings also when another crate in the build enables
  `rust_decimal/serde-float`. They became rounded numbers.
- Small decimals as Python writes them (`"3.333…E-7"`, 34 places) are rounded to 28
  places. They made the whole document unreadable.
- `ensure_known_enums` and `ensure_no_extension_data` allocate nothing for a document
  without findings: 0.1 ms instead of 4.5 ms for a year of quarter-hours.
  `to_json_canonical` takes 19 ms instead of 32.

### Time series *(breaking)*

- `total_over` with a period that does not end after it starts is
  `TotalError::EmptyPeriod`, and its audit is not complete.
- `IntervalReading` has `messart`. **silent** A peak (`MAXIMALWERT`) has no `quantity()`
  and no `to_energiemenge()`, and `from_intervals` writes `messart` back. Peaks mixed
  with means, peaks in a `Lastgang`, and an interval that does not go forward are a
  `SeriesError`.
- `Zaehlwerk::consumption` refuses a register in a unit such as `KW`
  (`ConsumptionError::UnitWithoutConsumption`).
- `Zeitraum::contains_instant` returns `Option<bool>`: `None` when the period does not
  say. It answered `true` for a `Zeitraum` of two dates, whatever the instant.

### Identifiers, attributes and bundles

- Identifiers compare with `String`, and with text on the left side.
- `Zaehlpunkt` and `Zaehlpunktart` have a JSON Schema and an OpenAPI schema.
- A MaLo-ID that starts with `0` is `InvalidFormat`, whatever its check digit.
- **silent** `set_zusatz_attribut` leaves one entry of its name; it kept later duplicates.
- `AttributKey<T>` is `Clone`, `Eq` and `Hash` for every `T`.
- **silent** `audit_buendel` reports an unreadable object code once, and not as a missing
  object too.
- **silent** `iso8601_duration::parse` reads `P0Y0M0DT15M`, and `offset_time::parse`
  refuses `6:30`.

### Removed *(breaking)*

| Removed | Use instead |
|---|---|
| `strict::field_path`, `index_path`, `extension_path` | `strict::Path`: `path.field(name)`, `path.index(i)`, `path.extension(key)` |
| `&str` in `collect_unknown_enums`, `collect_extension_paths`, `UnknownEnumValue::new` | `&strict::Path`, starting at `Path::Root` |

### Schema deltas

- Schema version unchanged: **v202607.1.0**. No enum membership or codelist changes.

## [0.17.0] — 2027-01-01

Documents and numbers that were silently changed are now kept or refused, and the
API is smaller. Most breaking changes are compile errors. Those that change what a
program does without one are marked **silent**.

### Security

- `.validate()`, and decoding a `Validated<T>`, panicked on amounts near the end
  of the `Decimal` range. A counterparty's invoice could bring a process down.
  Such an amount is now a validation failure.
- The limits for untrusted JSON could be bypassed with empty containers, with
  `ZusatzAttribut.wert`, and with unknown documents in `AnyBo`. They now count
  every container of the document, before anything is decoded.
- `#![forbid(unsafe_code)]` (was `deny`), and a `SECURITY.md`.

### JSON *(breaking)*

- `Bo4eJsonExt` has one reader and two writers: `from_json` (text or bytes),
  `from_json_with(&JsonOptions)`, `from_json_value`, `to_json` and
  `to_json_canonical`. They replace the `*_german*`, `*_hardened*`, `*_bytes` and
  `*_value` methods and `JsonParseLimits`.
- `from_json` limits size (16 MiB), depth (128) and containers (100 000). Change
  them with `JsonOptions`, which can also refuse unknown fields and values.
- `JsonError` names the field (`kostenbloecke[0].kostenpositionen[2].einzelpreis`),
  line and column.
- **silent** A `_typ` that names another type is an error, also in `from_json_value`.
  Plain `serde_json` stays lenient.
- **silent** An unknown enum value is kept: `Unknown` became `Unknown(value)` and is
  written back as it was read. It used to be rewritten to `"UNKNOWN"`, which no
  other implementation accepts. Enums are therefore no longer `Copy`.
- Canonical output no longer escapes keys twice, and takes a fraction of the time.
- **silent** Duplicate fields are refused by `AnyBo` and in extension data, as they were by
  every concrete type. `AnyBo` refuses anything that is not an object.
- `Bo4eStrict::unknown_enum_paths` is removed; `ensure_known_enums` returns a
  `StrictError` with every value and path.
- Extension data is private. `extension_data` reads it, `set_extension` and
  `remove_extension` change it; a key the type already has is refused.
- **silent** Decimals that are out of range, or so small that they would round to zero,
  are refused. Fractional numbers also decode when another crate enables
  `serde_json/arbitrary_precision`.
- **silent** `Adresse.landescode` reads as `DE` when it is missing, the default the
  schema states, and an explicit `null` is kept.

### Generated types *(breaking)*

- Every field is an `Option`, because the schema allows `null` everywhere. This
  changes the required fields of `Lastgang`, `Tarif` and a few others. They
  implement `Default`, and the key is still written when it is empty.
- The published JSON Schema no longer lists `"UNKNOWN"` as an enum value.

### Time series *(breaking)*

- `Bo4eTimeSeries::total` and `total_over` replace `total_energy`, `integrate` and
  `Bo4eIntervals`. A total is complete, or an error that says why: a gap, an
  overlap, an unusable reading, or mixed units. It used to add up what was there.
  Energy from power is no longer rounded per interval.
- **silent** One-day and one-month intervals follow German legal time, so the days of 23 and
  25 hours audit as complete. `german_midnight` and `gas_day_start` are public.
- `Zaehlwerk::consumption` takes a register overflow only where the reading says
  so. A reading that fell was taken for one, which turned a small
  correction into an enormous consumption.
- **silent** `from_intervals` refuses mixed units and registers.

### Identifiers *(breaking)*

- Every identifier is `Copy`, stored inline, and never allocates.
- Removed `TranchennummerId` and `AkivId`: no published document defines either. A
  tranche is identified by a MaLo-ID.
- **silent** `Iban` checks the national structure of 89 countries and refuses the check digits
  `00`, `01` and `99`. `Bic` accepts digits in the party prefix, as ISO 9362 does.
- **silent** `EicCode` refuses `-` in the two characters of the issuing office.
- **silent** `ObisCode` keeps `&` apart from `*`: it marks a value reset by hand.
- One name per operation: `from_base` (was also `from_prefix`, `new_from_prefix`),
  `to_grouped_string` (was `grouped`), `MarktpartnerId::authority()` (was also
  `is_bdew`, `is_dvgw`, `is_gln`, `nad_agency_code`). `marktpartner_id_as_i64`
  is removed, because an integer has lost the leading zeros.
- **silent** The bundle audit reports `AnzahlUngleich` when two object codes the codelist
  requires equally often are not.

### Validation *(breaking)*

Every change to a rule here is **silent**.

- Price times quantity uses the units. `5.8200 ct/kWh × 3,660 kWh =
  213.01 €`, the schema's own example, was rejected, and an amount 100 times too
  large passed. A price without `einheit` is no longer checked.
- A `Zeitraum` of two instants is ordered by instant. It was also ordered by
  date, which rejected valid periods whose offsets differ.
- Totals are compared at the precision they state, as line totals were.
- Equal start and end values pass for every pair of dates or instants.
- The order of `bilanzierungsbeginn` and `bilanzierungsende` is no longer a
  conformance rule, because BO4E does not state it. It is
  `quality::bilanzierung_dates_are_ordered`.
- `zuZahlen` and `rabattNetto` may be in another currency than the totals; tax
  lines may not.
- Every defect of a `Rechnung` is reported, not only the first.
- New rules: a Stornorechnung names the original invoice; date order on
  `Buendelvertrag`, `Vertragsteil`, `Kostenposition` and `Fremdkostenposition`;
  price times quantity on `Fremdkostenposition`, `Angebotsposition` and
  `Rechnungsposition`; the sums of `Kostenblock`, `Fremdkostenblock` and
  `Fremdkosten`; unique `_id`s within a `Tarifpreiszeitscheibe`.
- New quality rules `rechnung_netto_matches_positions` and
  `rechnung_steuer_matches_positions`.
- `validate_rechnung_arithmetic`, `validate_kostenposition_arithmetic` and
  `validate_bilanzierung_dates` are replaced by one function per rule.

### Helpers *(breaking)*

- `WertExt::wert()` reads the amount of an optional `Betrag`, `Menge` or `Preis`
  and replaces the `*_decimal()` accessors.
- `Zeitraum::duration` is `dauer_parsed`.
- **silent** `vorauszahlungen_summe()` is `None` unless every prepayment has an amount.
- `Menge::convert_to` works for a unit and itself, and among `MONAT`, `QUARTAL`,
  `HALBJAHR` and `JAHR`.
- `time_serde`, `decimal_serde` and `schema_helpers` are private.

### Removed *(breaking)*

Besides what the sections above name:

| Removed | Use instead |
|---|---|
| `Lastgang::new`, `Tarif::new` | a struct literal with `..Default::default()`, or the builder |
| `Rechnung::is_storno`, `is_original` | `ist_storno == Some(true)`, `ist_original == Some(true)` |
| `Rechnung::period_start`, `period_end` | `rechnungsperiode`, then `Zeitraum::bounds()` |
| `Rechnungsposition::lieferung_von_date`, `lieferung_bis_date`, `lieferungszeitraum_contains` | `lieferungszeitraum`, then `Zeitraum::bounds()` or `contains(date)` |
| `PreisblattNetznutzung::validity`, `is_valid_at` | `gueltigkeit`, then `Zeitraum::bounds()` or `contains(date)` |
| `check_digit(base)` on every identifier, `EicCode::compute_check_char` | `from_base(base)`; the check digit is its last character |
| `EicCode::type_char` | `eic_type().as_char()` |
| `to_eic_code` on `BilanzkreisId`, `BilanzierungsgebietId` | `EicCode::from(id)` |
| `is_german` on `MeloId`, `Zaehlpunktbezeichnung`, `Iban`, `Bic` | `country_code() == "DE"` |
| `Bic::institution_code`, `location_code` | `party_prefix()`, `party_suffix()` |
| `MarktpartnerId::unb_agency_code` | `authority().unb_agency_code()` |
| `MarktpartnerId::to_i64` | none: an integer loses the leading zeros |
| `Bo4eTimeSeries::placed`, `usable_intervals` | `intervals()`, filtered with `IntervalReading::is_usable` |
| `Bo4eTimeSeries::span`, `all_values_usable` | `audit()`: its `period`, `unusable` and `unplaced` |
| `Bo4eTimeSeries::sum`, `integrated_unit` | `total()`, which returns the unit too |
| `Bo4eTimeSeries::expected_interval` | `interval_length()` |
| `IntervalReading::converted_to`, `with_index` | `quantity()` and `Mengeneinheit::conversion_factor`; none |
| `Zaehlwerk::total_consumption` | `consumption()` |
| `timeseries::Reading`, `PlacedValue` | `RegisterReading`, `IntervalReading` |
| `garde::Validate` on the identifiers | nothing: one that exists is valid |
| `IBAN_MIN_LEN`, `IBAN_MAX_LEN` | none: the length depends on the country |
| `zusatz_attribut_in`, `zusatz_attribut_str_in`, `set_zusatz_attribut_in`, `remove_zusatz_attribut_in` | the same without `_in`, with `&namespace.name(key)`; or an `AttributKey` |
| `has_zusatz_attribute_in`, `zusatz_attribut_namespaces` | `zusatz_attribute_in(&ns).next().is_some()`; `Namespace::split` on each name |

### Schema deltas

- Schema version unchanged: **v202607.1.0**. No enum membership or codelist changes.

## [0.16.0] — 2026-12-15

Balance-group identifiers now match the German market.

### Security

- Requires `serde_json` ≥ 1.0.157. With older versions a crafted extension value
  (`"$serde_json::private::RawValue"`) bypasses the nesting limit and aborts the
  decoding process with a stack overflow (RUSTSEC-2026-0650); 1.0.157 also fixes
  RUSTSEC-2026-0649 and -0659. If your lockfile is older, run
  `cargo update -p serde_json`.

### Fixed *(breaking)*

- `Bilanzierung.bilanzkreis` is `Option<String>` (was `Option<EicCode>`). Gas
  balance groups are not EICs (Trading Hub Europe: `THE0BFH…`), so every gas
  `Bilanzierung`, and any `AnyBo` list that held one, failed to decode.
  Narrow it with `Bilanzierung::bilanzkreis_checked()`.
- `BilanzkreisId` accepts EIC object types `X` **and `Y`**. Since 1 June 2018 BDEW
  assigns a company's further balance groups a `Y` code with EIC function
  "Balance Group" (BDEW-AWH EIC-Vergabe V1.0, §3.5.1). The JSON Schema / OpenAPI
  pattern is now `^[A-Z0-9]{2}[XY][A-Z0-9-]{12}[A-Z0-9]$`.

### Changed *(breaking)*

- `BilanzkreisId::EIC_TYPE` / `BilanzierungsgebietId::EIC_TYPE` are replaced by
  `EIC_TYPES: &[EicType]`.
- A wrong object type returns `IdentifierError::WrongEicType { allowed, found }`
  (was `InvalidFormat`).
- Feature `builder` implies `versioned`, and `decimal` implies `serde`; alone they
  had nothing to act on. `indexmap` moves from `serde` to `json`, the only
  feature that uses it.

### Added

- `Bilanzierung::bilanzkreis_checked()`.
- `eic_type()` on `BilanzkreisId` and `BilanzierungsgebietId`, without allocating.

### Schema deltas

- Schema version unchanged: **v202607.1.0**. No enum membership or codelist changes.

## [0.15.0] — 2026-11-07

Removes everything that does not read, type or guard a BO4E payload. JSON wire
format, validation, identifiers and MSRV (1.88) are unchanged.

### Added

- `FromStr` on every generated enum, no feature needed. Strict like `from_wire`:
  `"UNKNOWN"` and undefined values return `UnknownVariant`. `Deserialize` stays
  lenient.

### Changed *(breaking)*

- `Namespace::from_static` is a `const fn` returning `Namespace` (was `Result`):
  `const HEMS: Namespace = Namespace::from_static("hems");`. An invalid literal
  panics, which in a `const` is a compile error. Use `Namespace::new` for runtime
  strings.

### Removed *(breaking)*

| Removed | Use instead |
|---|---|
| feature `sqlx` | Bind `id.as_ref()` / `e.as_wire()`; read a string and `.parse()`. Works with any driver. |
| feature `strum` | `parse` / `from_wire`, `iter_known()` / `VARIANTS`, `as_wire()` |
| features `tracing`, `metrics` | Log or count the returned errors in your application. |
| `identifier_deser_failure_count()`, `decimal_from_json_number_count()`, `json_limit_hit_counters()`, `JsonLimitHitCounters` | As above. |
| `Namespace::{MAKO, HEMS, EDMD, MABIS, REGISTERED}`, `Namespace::is_registered()` | `const MAKO: Namespace = Namespace::from_static("mako");` |
| `to_json_snake_case`, `from_json_snake_case`, `from_json_snake_case_bytes`, `from_json_snake_case_hardened`, `from_json_snake_case_bytes_hardened` | `to_json_german` / `to_json_canonical` and the German readers. |

If you relied on rubo4e enabling sqlx's default features, enable them on your own
`sqlx` dependency.

## [0.14.0] — 2026-08-30

Additions beside the generated schema; BO4E `v202607.1.0` is unchanged. A
generated enum is never forked — see [Beyond the Schema](https://hupe1980.github.io/rubo4e/docs/beyond-the-schema/).

### Changed *(breaking)*

- `TechnischeRessource`'s `zugeordneteSteuerbareRessourceId`, `zugeordneteMarktlokationId`
  and `vorgelagerteMesslokationId` are now `Option<SrId>` / `Option<MaloId>` / `Option<MeloId>`
  (were `Option<String>`). Use `.as_deref()` for the `&str`; build with `SrId::new(s)?` or `SrId::from_base(base)?`.

### Added

- MaBiS / e-mobility Modell 2 (BK6-20-160) support — see [Beyond the Schema](https://hupe1980.github.io/rubo4e/docs/beyond-the-schema/):
  - `Zaehlpunkt` / `Zaehlpunktart` in `identifiers`; `Zaehlpunkt::as_melo_id()` returns `None` for every kind that is not a Messlokation.
  - `Bilanzierung::aggregationszustaendigkeit()` / `aggregation_ruht()` / `is_modell_2()` and `convenience::Aggregationszustaendigkeit`.
  - `Marktlokation::bilanzierungsgebiet_checked()` (ENTSO-E object type `'Y'`); the field stays `String`.
  - `TechnischeRessource::is_emobilitaetsladesaeule()` / `is_emobilitaet()`.
- `Zaehlpunktbezeichnung` — the 33-character Zählpunktbezeichnung, sharing one validator with `MeloId`.
  `From<MeloId>` widens; `into_melo_id()` narrows.
- Typed `ZusatzAttribut` keys: `AttributKey<T>` and `zusatz_attribut::well_known` (currently `mabis:zaehlpunkt`);
  namespace `mabis` joins `mako`, `hems` and `edmd`.
- `rubo4e::zusatz_attribut`: `Namespace` (`namespace:key` convention) and `ZusatzAttributeExt`
  (get / set / remove / list / serde-typed values) on all 95 BO4E types with `zusatzAttribute`;
  `remove_zusatz_attribute_in` strips one system's entries. Wire form is the flat name (`"hems:eebus-ski"`).
- `rubo4e::lokationsbuendel`: the BDEW "Codeliste der Lokationsbündelstrukturen" v1.0 as static data
  (15 structures, 27 object codes); `Lokationsbuendelcode` / `LokationsbuendelObjektcode` (check digit enforced),
  `Objektrolle::from_code`, the `Lokationsbuendel` view, and `Lokationszuordnung::audit_buendel()`.
  The generated code fields stay `Option<String>`. See [Lokationsbündel](https://hupe1980.github.io/rubo4e/docs/lokationsbuendel/).
- `IntervalReading` and `Bo4eIntervals` over `Lastgang`, `Zeitreihe` and `Energiemenge`, with `to_zeitreihenwert` /
  `to_energiemenge` / `Zeitreihe::from_intervals` / `Lastgang::from_intervals`, `IntervalReading::energy()` and
  `total_energy()` (kWh). Unusable readings are skipped, not counted as zero. See [Time Series & Units](https://hupe1980.github.io/rubo4e/docs/timeseries/#one-reading-shape-for-all-three).

## [0.13.0] — 2026-08-27

Also covers 0.10.0 (2026-08-24), 0.11.0 (2026-08-26) and 0.12.0 (2026-08-27),
which were tagged without their own entries.

Wire-format correction (`_version`, COM `_typ`, `Rechnung` dates) — not optional if you
exchange JSON with other BO4E implementations. Schema snapshot advances to **v202607.1.0**.

### Fixed *(breaking)*

- `_version` was written as the release tag `v202607.0.0`; it is now the wire spelling `202607.1.0`,
  as is `Bo4eObject::schema_version()`. **Migration:** match the series (`schema_series()`, `"202607"`),
  not the full triple; rewrite stored rows once with `UPDATE … SET _version = '202607.1.0'`.
- COMs now stamp `_typ` in `Default` and the builder, as BOs always did.
- `Zeitraum.enddatum` is inclusive (per BO4E): `contains(enddatum)` is `true` and a single-day Zeitraum validates.
  Renames: `as_closed_range()` → `as_inclusive_range() -> Option<RangeInclusive<Date>>`;
  `as_half_open_range()` → `bounds() -> (Option<Date>, Option<Date>)`;
  `Rechnung::billing_period()` → `Option<RangeInclusive<Date>>`; `PreisblattNetznutzung::validity()` → `(Option<Date>, Option<Date>)`.
- `Rechnung.rechnungsdatum` / `faelligkeitsdatum` are `time::OffsetDateTime` (schema `date-time`); payloads from
  BO4E-python / .NET failed to decode. **Migration:** use `rechnungsdatum_date()` / `faelligkeitsdatum_date()` or `.date()`.
- `Messpreistyp`: `MESSPREIS_G2_5` and `MESSPREIS_G25` no longer collide. **Migration:** `MESSPREISG25` → `MesspreisG25`;
  old `MesspreisG25` (meant G 2.5) → `MesspreisG2_5`; same for the `SmartMeter…` pair.
- `Kontaktweg.kontaktwert` (was `Decimal`), `MarktgebietInfo.marktgebiet` and `StandorteigenschaftenStrom.regelzone`
  (were `EicCode`) are `Option<String>`; any `Geschaeftspartner` with a contact method failed to decode.
- `bo_type()` returns the type's own discriminant, not the payload's `_typ`; detect a mismatch with `value.typ != Some(value.bo_type())`.
- `.validate()` now descends into nested BOs, COMs and identifiers (`garde(dive)`), reporting each failure at its path.
  **Migration:** values that passed before may now fail.
- `.validate()` runs only schema-sourced rules: the `Rechnung` "two of three totals" rule moved to
  `validation::current::quality::rechnung_totals_are_complete`; the `zuZahlen` check is removed.
- `Marktlokation` / `Messlokation` validation requires **at most one** Ortsangabe (was exactly one).
- `Kostenposition` line-total check allows half a unit in the amount's last decimal place and skips positions with a `zeitmenge`.
- `validate_kostenposition_arithmetic` no longer panics on an amount at `Decimal`'s maximum scale.
- Every `from_json_*` entry point rejects trailing content after the document, matching `serde_json`.
- The snake_case readers now enforce the nesting-depth cap.
- The snake_case key transform no longer rewrites keys inside extension data (`KNOWN_FIELD_KEYS`); use `to_json_german` where extension data matters.
- Without `decimal`, a JSON number now deserializes into the `String` fallback (lexical form kept).
- `to_json_canonical()` now sorts inside sequences, tuples, tuple structs and enum variants.
- `ObisCode` `Eq` / `Hash` / `Ord` use the canonical string only, so `HashMap<ObisCode, _>::get("1-0:1.8.0")` works; `ObisCode` gains `Ord`.
- Identifier deserialization failures no longer log the rejected value (type, byte length and error only).
- `EicCode::compute_check_char` returns `'0'` for the all-`'0'` prefix instead of `None`.
- ISO 8601 durations allow a decimal fraction on the smallest component only (`P1.5DT1H` is rejected).
- `decimal_from_json_number_count()` now counts integer JSON numbers.
- Identifier schemas: `schemars` and `utoipa` now read one table, `rubo4e::identifiers::schema`; all identifiers (including `EicCode`) emit pattern, example and description.
- Rust-facing prose no longer leaks into published schema descriptions (`BdewArtikelnummer`, `Gasqualitaet`, `Rechnungstyp`, and feature-fallback fields).

### Changed *(breaking)*

- New `Bo4eTyped` trait over BOs and COMs with `TYP`, `TYP_WIRE`, `SCHEMA_VERSION`, `SCHEMA_SERIES` and
  `typ_wire()` / `schema_version()` / `schema_series()`; `Bo4eObject` / `Bo4eComponent` are sealed markers; not `dyn`-compatible.
  **Migration:** `T::BO_TYP` / `v.bo_type()` → `T::TYP`; import `Bo4eTyped`; `Vec<Box<dyn Bo4eObject<BoTyp = BoTyp>>>` → `Vec<AnyBo>` (`.into()`).
- `schemars/rust_decimal1`, `utoipa/decimal` and `utoipa/time` are enabled only by the `decimal` / `time` features.
  **Migration:** if you derive `JsonSchema` over your own `Decimal`, enable `schemars`'s `rust_decimal1` yourself.
- `BoTyp` / `ComTyp` variants are named after their types (wire values unchanged):

  | Before | After |
  |---|---|
  | `BoTyp::Preisblattdienstleistung` | `BoTyp::PreisblattDienstleistung` |
  | `BoTyp::Preisblatthardware` | `BoTyp::PreisblattHardware` |
  | `BoTyp::Preisblattkonzessionsabgabe` | `BoTyp::PreisblattKonzessionsabgabe` |
  | `BoTyp::Preisblattmessung` | `BoTyp::PreisblattMessung` |
  | `BoTyp::Preisblattnetznutzung` | `BoTyp::PreisblattNetznutzung` |
  | `BoTyp::Technischeressource` | `BoTyp::TechnischeRessource` |
  | `BoTyp::Steuerbareressource` | `BoTyp::SteuerbareRessource` |
  | `ComTyp::Aufabschlag` | `ComTyp::AufAbschlag` |
  | `ComTyp::Einheitspreisposition` | `ComTyp::EinheitsPreisposition` |
  | `ComTyp::Lastvariablepreisposition` | `ComTyp::LastvariablePreisposition` |
  | `ComTyp::Relativepreisposition` | `ComTyp::RelativePreisposition` |
  | `ComTyp::Zeitvariablepreisposition` | `ComTyp::ZeitvariablePreisposition` |
  | `ComTyp::Marktgebietinfo` | `ComTyp::MarktgebietInfo` |
  | `ComTyp::Standorteigenschaftengas` | `ComTyp::StandorteigenschaftenGas` |
  | `ComTyp::Standorteigenschaftenstrom` | `ComTyp::StandorteigenschaftenStrom` |
  | `ComTyp::Verwendungszweckpromarktrolle` | `ComTyp::VerwendungszweckProMarktrolle` |

- Word boundaries recovered in enum variants (wire unchanged): `Zaehlergroesse::G2komma5` → `G2Komma5`,
  `Rechnungstyp::Integrierte13teRechnung` → `Integrierte13TeRechnung` (likewise `Zusaetzliche13teRechnung` and
  `NetznutzungRechnungstyp`'s pair), `Dienstleistungstyp::Auslesung2xTaeglichFernauslesung` → `Auslesung2XTaeglichFernauslesung`.
- Versioning contract: the module path pins the **series**, the `rubo4e` version pins the **values**. Pin the crate
  version for a frozen variant set; guard with `T::VARIANTS` / `T::COUNT`.
- `JsonParseLimits` is `#[non_exhaustive]` and derives `PartialEq` / `Eq`. **Migration:** replace struct literals with
  `JsonParseLimits::unlimited().with_max_nesting_depth(Some(16))` (or `untrusted_defaults()` + `with_*`).
- `LimitedExtensionMap::try_insert` returns `Result` (displaced value or `ExtensionInsertError`) instead of `bool`;
  a full map can now overwrite an existing key.
- Decimal fields deserialize through `crate::decimal_serde` in both builds.

### Added

- `Zaehlwerk` register arithmetic: `consumption_between`, `readings`, `register_capacity`, `total_consumption`
  (handles wrap-around; `ConsumptionError` on `Z78_GERAETEWECHSEL`, impossible falls, unconvertible units).
- `rubo4e::timeseries` for `Lastgang` / `Zeitreihe`: `Bo4eTimeSeries::audit()` / `audit_over(range)` → `CoverageReport`;
  `placed()`, `span()`, `sum()`, `integrate()`. Not sealed. See [Time Series & Units](https://hupe1980.github.io/rubo4e/docs/timeseries/).
- `Zeitraum` instant ranges (`[start, end)`): `start_instant()`, `end_instant()`, `as_instant_range()`, `instant_duration()`,
  `contains_instant()`, `is_instant_range()`, `Zeitraum::from_instants`; `ZeitpunktError::MissingOffset`. `.validate()` checks start < end instant.
- `rubo4e::units`: `Mengeneinheit::dimension()` / `factor_to_base()` / `conversion_factor()` / `exact_duration()` /
  `energy_unit()` / `power_unit()` / `is_extensive()`; `Menge::convert_to()` / `as_duration()` / `energy_over()`.
- `Messwertstatus::is_measured()` / `is_substitute()` / `is_usable()`; `CoverageReport::unusable`.
- `Bo4eExtensions`: `extension_paths()` / `ensure_no_extension_data()` find undefined fields recursively (`UnknownFieldError`).
  A decode round-trip does not validate field names — see [Serialization](https://hupe1980.github.io/rubo4e/docs/serialization/#a-decode-does-not-validate-field-names).
- `from_json_value` / `from_json_value_hardened`; `strict::extension_path`; `json::DEFAULT_MAX_NESTING_DEPTH` (128).
- `offset_time::parse` / `format`; `Zeitraum::startuhrzeit_parsed` / `enduhrzeit_parsed`, `Umschaltzeit::umschaltzeit_parsed` → `(Time, Option<UtcOffset>)`.
- `rubo4e::iso8601_duration` (refuses `P1Y` / `P1M`); `Zeitraum::whole_days()` and `Zeitraum::duration()`.
- `Preisstaffel::contains` and `PreisstaffelSliceExt::select_for` (BO4E gap rule).
- `Iban` and `Bic` identifiers; `Zahlungsinformation.iban` / `.bic` stay `String`, checked via `iban_checked()` / `bic_checked()`.
- Validated newtypes: `StandorteigenschaftenStrom.regelzoneEic` and `Fremdkostenposition.gebietcodeEic` (`EicCode`), `Netzlokation.obiskennzahl` (`ObisCode`).
- `Rechnung` validates that `steuerbetraege` sum to `gesamtsteuer`.
- `Bo4eObject::schema_series()` (`"202607"`), the key for version dispatch.
- `Lastgang::new(…)` and `Tarif::new(…)` (the two BOs with `required` fields; no `Default`).
- `Validated<T>: Deserialize` — decoding validates.
- `rubo4e::validation::current` and `validation::current::quality`.
- `Eq` / `Hash` on generated structs and `AnyBo` (without `json`); `PartialOrd` / `Ord` on every generated enum (declaration order, `Unknown` last).
- `PgHasArrayType` for every generated enum.
- `decimal_serde::decimal_from_json_number_count()` (`bo4e_decimal_from_json_number_total` with `metrics`).
- `LimitedExtensionMap::get` / `len` / `is_empty` / `iter`, `ExtensionInsertError`, `JsonParseLimits::with_*`.
- `CrId`, `NebeId`, `SgId`, `PaketId`, `MaloVergabestelle`, `MpIdAuthority`, `LengthExpectation` added to the prelude.
- The generator deletes generated files a schema release retired.
- Fuzz targets build with `time`, `decimal` and `validate`; new `fuzz_deserialize_kosten`.

### Removed

- The `simd-json` feature (slower than `serde_json` at every size measured). **Migration:** drop it from your feature list; nothing else changes.
- Name- and suffix-based field typing in the generator; a `$ref`, `"format"` and `"type": "number"` are always authoritative.

### Documentation

- README, site and `docs/` corrected and rewritten (generator, validation, versioning, architecture, serialization);
  all convenience-API snippets and generated `from_wire` doctests now compile and run.

### Schema deltas   (v202607.0.0 → v202607.1.0)

```
- Messgroesse    +3 (PHASENWINKEL, LEISTUNGSFAKTOR, FREQUENZ)   -1 (PREISE)
- Mengeneinheit  +2 (HZ, DIMENSIONSLOS)
- removed enums: Lokationstyp, Mengenoperator
```

`Messgroesse::Preise` and the two enums are **gone**, not deprecated; update SQL `CHECK` lists and exhaustive
mappings that carry `PREISE`. `_version` now reads `202607.1.0`.

Library-side changes that behave like schema deltas:

- Several Rust variant identifiers changed (see *Changed (breaking)*); wire values, stored JSON and SQL `CHECK` lists are untouched.
- `Kontaktweg.kontaktwert`, `MarktgebietInfo.marktgebiet`, `StandorteigenschaftenStrom.regelzone` became `String`; their JSON Schema / OpenAPI output loses a numeric `pattern`.
- Stored `_version` from 0.9.0 and earlier is `"v202607.0.0"` and needs migration.

## [0.9.0] — 2026-08-17

### Fixed *(breaking)*

- `BilanzkreisId` pins EIC object type `'X'` (was `'Z'`, which rejected every real Bilanzkreis-ID).
  **Migration:** any `11Z…` value was not a Bilanzkreis-ID; re-source it from the ECS code registry.
- `EicDomain` / `EicCode::domain()` removed (misclassified object types). **Migration:** use `EicCode::eic_type()` → `EicType`.
- `AnyBo` deserialization now runs through the caller's deserializer: `AnyBo::from_json_snake_case` no longer returns
  empty typed fields, and hardened `max_nesting_depth` is enforced for `AnyBo`.
- `MaloId` check digits use the BDEW §8.1 algorithm (was a Luhn variant). **Migration:** recompute stored IDs with
  `MaloId::from_base(base)` and re-verify; e.g. `51238696780` → `51238696781`.
- `max_extension_value_bytes` / `max_extension_field_count` are enforced during parsing at every nesting level (were root-only).
- `--features time` alone now compiles.
- `_version` is pre-filled on construction for every BO and COM; deserialization keeps what the payload carries.
  **Migration:** exact-output assertions now include `_version`; stop setting it manually.
- snake_case key mapping is exact (generated `key_map.rs`); extension keys pass through unchanged.
  **Migration:** re-serialize snake_case JSON persisted by 0.8 or earlier from the German wire format.

### Added

- Identifiers `NebeId`, `CrId`, `SgId`, `PaketId`, `AkivId`, `BilanzkreisId`, `TranchennummerId`, `BilanzierungsgebietId`;
  `StandorteigenschaftenStrom.bilanzierungsgebiet_eic` is now `BilanzierungsgebietId`.
- `EicType` (seven ENTSO-E object types), `EicCode::new_from_prefix`, `ObisCode::as_str`.
- §8.2 identifiers share `from_base()`, `check_digit()`, `base()`, `CODETYP`.
- `MaloId::vergabestelle()`, `MarktpartnerId::authority()`, `nad_agency_code()` / `unb_agency_code()`.
- Opt-in MP-ID check digits: `MarktpartnerId::new_checked`, `has_valid_bdew_check_digit`, `has_valid_gln_check_digit`.
- `PgHasArrayType` for every identifier; `prelude::Validate`.
- Documentation site at <https://hupe1980.github.io/rubo4e>.

### Changed *(breaking)*

- `MaloId` enforces the leading Vergabestelle digit (`1`–`9`).
- `sqlx` no longer implies `json`.
- `*_hardened` methods on `Bo4eJsonExt` dropped the `Self: Bo4eExtensionData` bound.
- MSRV raised from 1.87 to 1.88.
- `ObisCode` stores a canonical form (`01-00:01.08.00` == `1-0:1.8.0`); output may differ from input.
  `ObisCode::to_bo4e_string()` removed — use `as_str()`.
- `ObisComponents` value groups are `u8` / `Option<u8>` (were `u32`); a group above 255 is rejected.
- All identifiers share `Deref<Target = str>`, `Borrow<str>`, `From<T> for String`; `ObisCode` gets a real schema.
- `NeloId`, `SrId`, `TrId` moved to an internal `ascii_ids` module (public paths unchanged).

### Removed

- `json::peek_typ_field` (internal helper).

### Schema deltas

- Schema version unchanged: **v202607.0.0**. No enum membership or codelist changes.
- Upstream **v202607.1.0** remains un-adopted.

## [0.8.0] — 2026-07-26

Uniform, feature-independent introspection and strict parsing on every generated enum.

### Added

- `Bo4eStrict` and `strict` (`versioned`): `ensure_known_enums()` / `unknown_enum_paths()` list every enum that fell to `Unknown`, by JSON path. Not sealed.
- `Bo4eEnum` trait (`versioned`, sealed).
- Without `strum`: `Display`, `AsRef<str>`, `VARIANTS`, `COUNT`, `iter_known()`.
- `from_wire` (strict; `Err(UnknownVariant)` incl. `"UNKNOWN"`), `as_wire`, `is_known`, `is_unknown`; `error::UnknownVariant`.

### Changed *(breaking)*

- Enum `Display` / `AsRef<str>` are hand-written (same output); `strum` derives reduced to `EnumString`, `EnumIter`, `IntoStaticStr`.
- sqlx `Encode` for enums always uses `as_wire()`.

### Schema deltas

- Schema version unchanged: **v202607.0.0**. No enum membership or codelist changes.
- Reviewed upstream **v202607.1.0**: removes `Mengenoperator` and `Lokationstyp`, trims `Messgroesse`, remodels `Zeitreihe`; not adopted yet.

---

Older history (0.1.0 – 0.7.0) is in the git log.
