+++
title = "Serialization"
description = "Read and write BO4E JSON in Rust: limits for untrusted input, errors that name the field, canonical output, strict enum and field checks."
weight = 30
+++

```rust
use rubo4e::{current::Marktlokation, json::Bo4eJsonExt};

let malo = Marktlokation::from_json(&body)?;   // &str, String, &[u8], Bytes …
let text = malo.to_json()?;
```

| You want to | Call |
|---|---|
| Read a document | `T::from_json(input)` |
| Read with your own limits, or refuse what BO4E does not define | `T::from_json_with(input, &JsonOptions)` |
| Read a `serde_json::Value` you already hold | `T::from_json_value(&value)` |
| Write a document | `value.to_json()` |
| Write it to hash or sign it | `value.to_json_canonical()` |

The methods come from the trait `Bo4eJsonExt` and exist on every BO, every COM and
`AnyBo`. They need the feature `json`; the strict checks also need `versioned`.

## Writing

`to_json` writes `_typ`, `_version` and `_id` first, then the other fields by
name, with BO4E's own German keys. Absent fields are left out, except the few that
the schema requires; those are written as `null`.

`to_json_canonical` sorts the keys of every object, so equal documents give equal
text. Keys are sorted and strings escaped as RFC 8785 (JCS) asks for. Amounts are
strings, so the number format of RFC 8785 matters only for numbers in extension
fields, which keep `serde_json`'s.

### `_typ` and `_version`

`Default::default()` and the builder set both, on every BO and COM, to what the schema
states. `_version` has no `v`: `202607.1.0`, where the Git tag is `v202607.1.0`.

Reading never changes them. A payload stamped `202501.0.0` keeps that value, and one
without `_version` stays without.

### Decimal amounts are written as JSON strings

`Betrag.wert`, `Preis.wert`, `Menge.wert` and every other `Decimal` field
serializes as a **quoted string**:

```json
{ "_typ": "BETRAG", "wert": "119.00", "waehrung": "EUR" }
```

BO4E-python and go-bo4e do the same, because a JSON number often passes through a
double and loses digits. BO4E's schema says `"type": "number"`, so strict validation
against that schema refuses the output of all three. BO4E-dotnet writes numbers. Both
spellings are read, but only the string is exact:

| Wire | Result |
|---|---|
| `"wert": "119.00"` | `119.00` |
| `"wert": 119.00` | `119`: the same amount, without its two decimals |
| `"wert": "12345678901234567890.12"` | exact |
| `"wert": "3.3E-7"` | `0.00000033`, as Python writes small decimals |
| `"wert": 12345678901234567890.12` | rounded to about 15 digits |
| `"wert": 9007199254740993` | exact: whole numbers skip the `f64` |

Places beyond the 28th are rounded. Writing gives a string in every build, also when
another crate turns on `rust_decimal/serde-float`.

Without the feature `decimal` the field is a `String` with the text as written.

## Reading

```rust
use rubo4e::json::{Bo4eJsonExt, JsonErrorKind};

match Rechnung::from_json(&body) {
    Ok(rechnung) => { /* … */ }
    Err(e) => {
        eprintln!("{e}");       // rechnungspositionen[3].einzelpreis.wert: invalid …
        e.path();               // Some("rechnungspositionen[3].einzelpreis.wert")
        e.line();               // Some(41), when reading text
        if let JsonErrorKind::WrongType { expected, found } = e.kind() { /* … */ }
    }
}
```

The default suits input from outside:

| | Default | Option |
|---|---|---|
| Size of the input | 16 MiB | `max_bytes` |
| Nesting | 64 levels | `max_depth` (up to 127) |
| Objects and arrays in the document | 100 000 | `max_containers` |
| Entries of all objects and arrays | 1 000 000 | `max_values` |
| A field BO4E does not define | kept, and written back | `deny_unknown_fields(true)` |
| An enum value BO4E does not define | kept, and written back | `deny_unknown_values(true)` |
| The `_typ` of the document names another type | error | |
| The `_typ` of a component inside it does | kept | `deny_unknown_values(true)` |

```rust
use rubo4e::json::{Bo4eJsonExt, JsonOptions};

let strict = JsonOptions::new()
    .max_bytes(256 * 1024)
    .deny_unknown_fields(true)
    .deny_unknown_values(true);
let malo = Marktlokation::from_json_with(&body, &strict)?;
```

The last two counts bound memory, not the size: `{}` is two bytes on the wire and a
whole struct once read. They are checked before anything is decoded. The defaults are
enough for a year of quarter-hours, about 70 000 objects with 300 000 entries. A
document that uses all of them can occupy about 200 MB, so lower them for an endpoint
that only takes small documents.

### Any Geschäftsobjekt

`AnyBo` reads the type from `_typ`:

```rust
use rubo4e::current::AnyBo;

match AnyBo::from_json(&body)? {
    AnyBo::Marktlokation(malo) => { /* … */ }
    AnyBo::Rechnung(rechnung) => { /* … */ }
    other => eprintln!("not handled: {}", other.typ_wire()),
}
```

### Plain serde

`serde_json::from_str`, an axum `Json<T>` extractor and every other serde format
work as well. They apply no limit beyond the parser's own depth, do not compare
`_typ`, and their errors name no field.

## Strict enums

Every generated enum has a variant `Unknown(…)` that keeps a value this schema
version does not define. A document from a newer schema is read, and written back
unchanged. Where typos and old codes must be refused, parse strictly:

```rust
use rubo4e::{Bo4eEnum, current::Zaehlertyp};

assert_eq!(Zaehlertyp::from_wire("WASSERZAEHLER"), Ok(Zaehlertyp::Wasserzaehler));
assert!(Zaehlertyp::from_wire("LFG").is_err());       // not in this schema version
let z: Zaehlertyp = "WASSERZAEHLER".parse()?;         // `FromStr` is the same strict parse

for v in Zaehlertyp::iter_known() {                   // never yields Unknown
    println!("{}", v.as_wire());
}
```

| Member | Purpose |
|---|---|
| `T::VARIANTS`, `T::COUNT`, `T::iter_known()` | the known variants (excluding `Unknown`) |
| `as_wire()`, `Display`, `AsRef<str>` | the canonical BO4E wire string |
| `T::from_wire(s)`, `s.parse()` | strict parse → `Result<T, UnknownVariant>` |
| `is_known()` / `is_unknown()` | whether this schema version defines the value |
| `Bo4eEnum` | all of the above, generic over the enum type |

### `Bo4eStrict` — the whole payload at once

`ensure_known_enums()` finds every unknown value, anywhere in the document, and
returns a `StrictError` with each value and its path:

```rust
use rubo4e::{Bo4eStrict, current::Netzlokation};

let nelo: Netzlokation = serde_json::from_value(body)?;   // never fails on enums
nelo.ensure_known_enums()?;                               // Err lists e.g. ["zaehler[1].zaehlertyp"]
```

It is implemented for every BO, COM, enum, and `AnyBo`. Unlike `Bo4eTyped` and
`Bo4eEnum` it is not sealed, so your own wrapper types can implement it.

## Fields BO4E does not define

Every BO and COM keeps the fields its schema does not define, and writes them back:

```rust
use rubo4e::json::{Bo4eExtensionData, Bo4eJsonExt};

let mut adresse = Adresse::from_json(r#"{"ort":"Köln","hausKennung":"A-1"}"#)?;
assert_eq!(adresse.extension_data().get("hausKennung").unwrap(), "A-1");

adresse.set_extension("etage", 3)?;
assert!(adresse.set_extension("ort", "Bonn").is_err());   // a schema field
```

They keep the order they arrived in. A struct holds at most 128 of them, with
names of at most 256 bytes, however it was read.

### A decode does **not** validate field names

A misspelled key is a field BO4E does not define. The decode returns `Ok`, and the
field it was meant to fill is `None`.

```rust
let body = serde_json::json!({
    "_typ": "KOSTEN",
    "kostenbloecke": [{ "kostenblockBEZEICHNUNG": "x" }]   // misspelled
});
let kosten: Kosten = serde_json::from_value(body.clone())?;   // cannot fail
assert_eq!(kosten.kostenbloecke.unwrap()[0].kostenblockbezeichnung, None);
```

`extension_paths()` finds such keys at any depth, and `ensure_no_extension_data()`
turns them into an error:

```rust
use rubo4e::json::Bo4eExtensions;

assert_eq!(kosten.extension_paths(), ["kostenbloecke[0].kostenblockBEZEICHNUNG"]);
kosten.ensure_no_extension_data()?;   // Err(UnknownFieldError { paths })
```

An extension field counts once, whatever it contains. A name that is not plain
`[A-Za-z0-9_]` is quoted in the path: `parent["a.b"]`.

To refuse such a document while reading it, set
`JsonOptions::new().deny_unknown_fields(true)`.

Use this check on documents you **produce**. A sender one schema release ahead
legitimately has fields you do not know. An unknown enum **value** is another
question, answered by [`ensure_known_enums()`](#bo4estrict-the-whole-payload-at-once).
Better than either is to build the value from the Rust types, where a wrong name does
not compile.

## ZusatzAttribute and namespaces

`zusatzAttribute` is BO4E's own list, on every BO and COM, for values the standard has
no field for. BO4E does not say how two systems share it: an `"id"` written by both is
one entry, and the second write wins. `rubo4e::zusatz_attribut` adds a
`namespace:key` convention:

```rust
use rubo4e::current::SteuerbareRessource;
use rubo4e::zusatz_attribut::{Namespace, ZusatzAttributeExt};

const HEMS: Namespace = Namespace::from_static("hems");   // an invalid name does not compile

let mut sr = SteuerbareRessource::default();
sr.set_zusatz_attribut(HEMS.name("eebus-ski"), "d1e2…d9e0");
assert_eq!(sr.zusatz_attribut_str(&HEMS.name("eebus-ski")), Some("d1e2…d9e0"));
```

On the wire it is an ordinary entry, `{"name": "hems:eebus-ski", "wert": "…"}`, that
any BO4E reader sees.

- Name the prefix after your system or the source of the data: `[A-Za-z0-9_-]+`. There
  is no registry. `Namespace::new` checks one that arrives at run time.
- `set_*` leaves one entry of that name, in the place of the first. Until then,
  duplicates that arrived are kept, and the getters read the first.
- `remove_zusatz_attribute_in(&namespace)` removes the entries of one system, for
  example before a document goes to a partner.
- A receiver may drop the list, so do not make it the only copy of a value.

### Typed keys, and the keys this crate defines

`AttributKey<T>` fixes a key and the type of its value. Any `Serialize` type works,
such as a code list of your own:

```rust
use rubo4e::zusatz_attribut::{AttributKey, Namespace, ZusatzAttributeExt};

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
enum Steuerungsvariante { Direktansteuerung, Ems }

const HEMS: Namespace = Namespace::from_static("hems");
const VARIANTE: AttributKey<Steuerungsvariante> = AttributKey::new(HEMS, "steuerungsvariante");

tr.set_zusatz_attribut_key(&VARIANTE, &Steuerungsvariante::Ems)?;
let read: Steuerungsvariante = tr.zusatz_attribut_key(&VARIANTE).unwrap()?;
```

rubo4e defines one key, in `zusatz_attribut::well_known`:

| Key | Type | Why |
|---|---|---|
| `mabis:zaehlpunkt` | [`identifiers::Zaehlpunkt`](@/docs/beyond-the-schema.md#the-zahlpunkt-that-is-not-a-messlokation) | a Zählpunktbezeichnung does not say what kind of point it names |

Other keys belong in your crate; see
[Beyond the Schema](@/docs/beyond-the-schema.md#the-test). Use a namespace only where
BO4E has no field: the characteristic of a control channel, for example, is
`SteuerkanalLeistungsbeschreibung`.

## Performance

Reading is one pass over the text, and the strict checks allocate only for what they
find. Measure it on your machine with `cargo bench --bench json_perf --all-features`.
