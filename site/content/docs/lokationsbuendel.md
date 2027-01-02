+++
title = "Lokationsbündel"
description = "The BDEW codelist of Lokationsbündelstrukturen as Rust data: what each code means, and an audit of a Lokationszuordnung against it."
weight = 25
+++

Behind one Netzanschluss sit Messlokationen, Marktlokationen and technische
Ressourcen. BDEW calls their arrangement a **Lokationsbündelstruktur** and exchanges
it as a code. rubo4e has the published codelist as data, and checks a bundle against
it.

## There is no `Lokationsbuendel` business object

BO4E has no such type. One BO and one field on each participant carry the bundle:

| Carries | Where | Type |
|---|---|---|
| the bundle | `Lokationszuordnung` | lists of MaLo / MeLo / NeLo / SR / TR |
| *which* structure | `Lokationszuordnung.lokationsbuendelcode` | `Lokationsbuendelcode` |
| *where in it* an object sits | `<BO>.lokationsbuendelObjektcode` | `LokationsbuendelObjektcode` |

`zuordnung.buendel()` returns a `Lokationsbuendel`, a view for reading. It adds
nothing to the JSON.

## The two codes

Both have 13 digits and end in the [check digit](@/docs/identifiers.md#bdew-check-digit-procedures)
a MaLo-ID uses:

```rust
use rubo4e::identifiers::Lokationsbuendelcode;

let code = Lokationsbuendelcode::new("9992000000026").unwrap();
assert_eq!(code.to_grouped_string(), "9992 00000 002 6");             // as printed
assert!(Lokationsbuendelcode::new("9992000000062").is_err());         // swapped digits
```

They are two types, so a structure code cannot take the place of an object code.

### The codes stay `String` on the generated structs

One mistyped code would otherwise make the whole location unreadable. The accessor
checks on demand:

```rust
use rubo4e::current::TechnischeRessource;
use rubo4e::lokationsbuendel::LokationsbuendelObjekt;

let tr = TechnischeRessource {
    lokationsbuendel_objektcode: Some("9992000001024".into()),
    ..Default::default()
};

let code = tr.lokationsbuendel_objektcode().unwrap().unwrap();
assert_eq!(code.as_str(), "9992000001024");
```

## What an object code means

An object code states the type of the object, its level, and the direction of its
energy flow:

```rust
use rubo4e::current::TechnischeRessource;
use rubo4e::lokationsbuendel::{Flussrichtung, LokationsbuendelObjekt, Objekttyp};

let heat_pump = TechnischeRessource {
    lokationsbuendel_objektcode: Some("9992000001024".into()),
    ..Default::default()
};

let rolle = heat_pump.objektrolle().unwrap();
assert_eq!(rolle.objekttyp, Objekttyp::TechnischeRessource);
assert_eq!(rolle.richtung, Some(Flussrichtung::Verbrauch));
assert_eq!(rolle.ebene, 1);
```

The codelist knows four types of object: NeLo, MeLo, MaLo and TR. BO4E puts an object
code on `SteuerbareRessource` as well, but no code stands for one, so the audit leaves
those alone.

## The published codelist, as data

15 structures and 27 object codes, with how many of each object a structure allows:

```rust
use rubo4e::lokationsbuendel::{Lokationsbuendelstruktur, Objektfunktion};

let s = Lokationsbuendelstruktur::from_wire("9992000000026").unwrap();
assert_eq!(s.bezeichnung, "Verbrauch mit einer Messlokation (Standard)");

// Exactly one Messlokation, measuring at the Netzübergabe.
let melo = s.objekt("9992000001032").unwrap();
assert_eq!(melo.cardinality(), "1");
assert!(melo.is_mandatory());
assert_eq!(melo.rolle().funktion, Some(Objektfunktion::Netzuebergabe));

// Any number of technische Ressourcen behind it.
let tr = s.objekt("9992000001024").unwrap();
assert_eq!(tr.cardinality(), "0-N");
assert!(tr.permits(0) && tr.permits(9_999));
```

The 15 structures, by code:

| Code | Bezeichnung |
|---|---|
| `9992 00000 001 8` | Verbrauch ohne Messlokation (Pauschal) |
| `9992 00000 002 6` | Verbrauch mit einer Messlokation (Standard) |
| `9992 00000 003 4` | Erzeugung mit einer Messlokation |
| `9992 00000 004 2` | Erzeugung ohne getrennt gemessene Erzeugung |
| `9992 00000 006 8` | Verbrauch mit flexibler Hinterschaltung ohne Erzeugung |
| `9992 00000 007 6` | Verbrauch mit flexibler Hinterschaltung und nicht getrennt gemessener Erzeugung |
| `9992 00000 008 4` | Verbrauch mit flexibler Hinterschaltung und getrennt gemessener flexibler Erzeugung |
| `9992 00000 010 9` | Summenmessung Verbrauch ohne Erzeugung |
| `9992 00000 011 7` | Summenmessung mit mindestens einer ungemessenen Erzeugung |
| `9992 00000 012 5` | Summenmessung mit mindestens einer separat gemessenen Erzeugung |
| `9992 00000 013 3` | Erzeugung mit getrennt gemessener Erzeugung |
| `9992 00000 015 9` | Erzeugungskaskade mit ungemessener Erzeugung |
| `9992 00000 016 7` | Erzeugungskaskade mit gemessener und ungemessener Erzeugung |
| `9992 00000 017 5` | Verbrauchskaskade mit ungemessenen TR (Wärmepumpenkaskade) |
| `9992 00000 018 3` | Verbrauchskaskade mit ungemessenem Verbrauch und gemessener Erzeugung |

A valid code outside this list gives `None`, not an error: the codelist leaves complex
structures to bilateral agreement, and BDEW may extend it.

## Auditing a bundle

`audit_buendel()` checks a `Lokationszuordnung` against the structure it declares:

```rust
use rubo4e::current::{Lokationszuordnung, Marktlokation, Messlokation};
use rubo4e::lokationsbuendel::{Befund, LokationsbuendelExt, Objekttyp};

let zuordnung = Lokationszuordnung {
    lokationsbuendelcode: Some("9992000000026".into()),
    marktlokationen: Some(vec![Box::new(Marktlokation {
        lokationsbuendel_objektcode: Some("9992000001016".into()),
        ..Default::default()
    })]),
    // The structure requires exactly one Messlokation, and there is none.
    ..Default::default()
};

let report = zuordnung.audit_buendel();
assert!(!report.is_conformant());
assert!(report.befunde.contains(&Befund::AnzahlVerletzt {
    code: "9992000001032".into(),
    objekttyp: Objekttyp::Messlokation,
    gefunden: 0,
    erwartet: "1".into(),
}));
```

What it finds:

| `Befund` | Means |
|---|---|
| `StrukturcodeFehlt` | no `lokationsbuendelcode` |
| `StrukturcodeUngueltig` | present, but not a valid BDEW code |
| `StrukturUnbekannt` | valid, but not one of the 15 |
| `ObjektcodeFehlt` | an object states no place in the structure |
| `ObjektcodeUngueltig` | its code fails the check digit |
| `ObjektcodeUnbekannt` | valid, but not in the catalogue |
| `ObjekttypWiderspruch` | a Marktlokation carrying a Messlokation's code |
| `ObjektcodeNichtInStruktur` | catalogued, but the declared structure does not use it |
| `AnzahlVerletzt` | the count is outside `Starr`/`Flexibel` bounds — including zero where one is required |
| `AnzahlUngleich` | two object codes the structure requires equally often are not (structures 006, 007, 008 and 016) |

Object-level checks still run when the structure code is missing. Each defect is
reported once: an object whose code is unreadable may be the one a count is short of,
so the count is not reported as well.

### `audit_buendel()` is not `validate()`

BO4E requires none of this, so `.validate()` does not run it. A `Lokationszuordnung`
without any code is valid.

## § 14a EnWG

A steuerbare Verbrauchseinrichtung is a `TechnischeRessource` whose object code says
`Flussrichtung::Verbrauch`. It is billed through the Marktlokation on the same level.

```rust
use rubo4e::current::Lokationszuordnung;
use rubo4e::lokationsbuendel::{LokationsbuendelExt, Objekttyp};

let zuordnung = Lokationszuordnung::default();
let buendel = zuordnung.buendel();

// Heat pumps, wallboxes, storage heaters — not a PV inverter, and not a battery,
// whose code says "Verbrauch & Erzeugung (Speicher)".
for tr in buendel.verbrauchs_ressourcen() {
    let _ = tr;
}

// Everything on one level, with the type its code stands for.
let level_one = buendel.objekte_auf_ebene(1);
let _: &[(Objekttyp, &str)] = &level_one;
```

BO4E has no field for who steers the device, or for the identifier of the
Steuerungseinrichtung. Carry both as
[namespaced attributes](@/docs/serialization.md#zusatzattribute-and-namespaces).

## Feature gates

| Item | Needs |
|---|---|
| `Lokationsbuendelcode`, `LokationsbuendelObjektcode` | `identifiers` (default) |
| the codelist — `Lokationsbuendelstruktur`, `Objektrolle`, `STRUKTUREN`, `OBJEKTROLLEN` | nothing |
| `LokationsbuendelExt`, `LokationsbuendelObjekt`, `Lokationsbuendel`, `audit_buendel` | `versioned` |

## Source

EDI@Energy / BDEW, **"Codeliste der Lokationsbündelstrukturen"**, version 1.0,
published 31 March 2023, to be applied from 1 October 2024.
