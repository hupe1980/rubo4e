+++
title = "Beyond the Schema"
description = "What to do when a German market rule needs a fact BO4E has no field for, with BK6-20-160 Modell 2 (e-mobility charging) as the worked example."
weight = 47
+++

Market rules such as GPKE, MaBiS and the BNetzA Festlegungen sometimes need a fact
BO4E has no field for. There are three answers, tried in this order:

1. **BO4E has it somewhere else.** Use that field.
2. **The fields BO4E has express it together.** Read it from them.
3. **It is missing, and it qualifies a BO4E field.** Carry it in a
   [typed `ZusatzAttribut` key](@/docs/serialization.md#typed-keys-and-the-keys-this-crate-defines).

A generated enum is never extended. Other BO4E implementations do not know the new
value, and rubo4e's own [strict check](@/docs/serialization.md#strict-enums)
refuses it.

## The test

An addition belongs in rubo4e only if the answer is yes:

> **Does it read, type, or guard a value that arrives in a BO4E payload?**

Anything else belongs in your own crate.

## Modell 2

BNetzA **BK6-20-160** lets charging sessions be settled one by one. In
**Modell 2**, the energy of a Marktlokation is settled in another
Bilanzierungsgebiet than that of its network operator. These are the facts an
implementation needs:

| Fact | Where it is | Answer |
|---|---|---|
| the MaLo runs under Modell 1 or 2 | `Bilanzierung.abwicklungsmodell` | 1 |
| it is a charging point | `TechnischeRessource.emobilitaetsart` | 1 |
| its Bilanzierungsgebiet | `Marktlokation.bilanzierungsgebiet` | 1 |
| nobody aggregates its energy | no `aggregationsverantwortung`, and `Modell2` | 2 |
| the Netzgangzeitreihe (NGZ) | a `Lastgang` at a Zählpunkt | 2 |
| what kind of Zählpunkt an ID names | `identifiers::Zaehlpunkt` | 3 |
| Regelzone, validity and owner of the Bilanzierungsgebiet | not in rubo4e: no BO4E field holds them | — |

### Bilanzierungsgebiet

BO4E names no format for `Marktlokation.bilanzierungsgebiet`, so the field is a
`String`. MaBiS does: *"Jedes BG ist durch einen eindeutigen Energy Identification
Code (EIC) zu kennzeichnen"*. Check it on demand:

```rust
use rubo4e::current::Marktlokation;

let malo = Marktlokation {
    bilanzierungsgebiet: Some("11YN-0000-0001-Q".into()),
    ..Default::default()
};
assert!(malo.bilanzierungsgebiet_checked().unwrap().is_ok());   // a Y code; an X code fails
```

### Charging point

`Verbrauchsart` on the Marktlokation has no value for it. The technische Ressource
does:

```rust
use rubo4e::current::{EMobilitaetsart, TechnischeRessource};

let ladesaeule = TechnischeRessource {
    emobilitaetsart: Some(EMobilitaetsart::EMobilitaetsladesaeule),
    ..Default::default()
};
assert!(ladesaeule.is_emobilitaetsladesaeule());
```

### Resting Aggregationsverantwortung

In Modell 2 the Aggregationsverantwortung *"ruht"*. `Aggregationsverantwortung` has
only `UENB` and `VNB`, so the state is an absent field together with `Modell2`:

```rust
use rubo4e::current::{Abwicklungsmodell, Bilanzierung};
use rubo4e::convenience::Aggregationszustaendigkeit;

let ruhend = Bilanzierung {
    abwicklungsmodell: Some(Abwicklungsmodell::Modell2),
    ..Default::default()
};
assert!(ruhend.aggregation_ruht());

// An absent field alone says nothing.
assert_eq!(
    Bilanzierung::default().aggregationszustaendigkeit(),
    Aggregationszustaendigkeit::Unbekannt,
);
```

### Netzgangzeitreihe

`NGZ` is not a `Zeitreihentyp`, and that is correct: the enum holds the codes for
*summed* series, such as `NZR`, the sum exchanged between two Bilanzierungsgebiete.
An NGZ is one measured series at one Zählpunkt, so it is a `Lastgang`, read with
[`Bo4eTimeSeries`](@/docs/timeseries.md).

### The Zählpunkt that is not a Messlokation

`Messlokation.messlokationsId` holds a 33-character Zählpunktbezeichnung. Not every
Zählpunktbezeichnung names a Messlokation, though. The BDEW Anwendungshilfe (§ 1.6.2)
says of the Zählpunkt (eMob):

> Hinweis: Für den Zählpunkt (eMob) wird nicht die ID der Messlokation
> (Zählpunktbezeichnung) verwendet.

The two look alike as text, so `Zaehlpunkt` states the kind, and the compiler keeps
them apart:

```rust
use rubo4e::current::Messlokation;
use rubo4e::identifiers::{Zaehlpunkt, Zaehlpunktart, Zaehlpunktbezeichnung};
use rubo4e::zusatz_attribut::{well_known, ZusatzAttributeExt};

let zp = Zaehlpunkt::new(
    Zaehlpunktart::NetzgangzeitreiheEmob,
    Zaehlpunktbezeichnung::new("DE0000000000000000000000000000042")?,
);
assert_eq!(zp.as_melo_id(), None);

// It travels on the Messlokation, under the key `mabis:zaehlpunkt`.
let mut melo = Messlokation::default();
melo.set_zusatz_attribut_key(&well_known::ZAEHLPUNKT, &zp)?;
```

### A Marktlokation without an address

A mobile Marktlokation has no address and no Messlokation. It
[validates](@/docs/validation.md#ortsangabe): BO4E requires neither.

## Feature gates

| Item | Needs |
|---|---|
| `Zaehlpunktbezeichnung`, `Zaehlpunkt`, `Zaehlpunktart` | `identifiers` (default) |
| `bilanzierungsgebiet_checked`, `aggregationszustaendigkeit`, `is_emobilitaetsladesaeule` | `versioned` |
| `well_known::ZAEHLPUNKT`, typed keys | `json` |

## Sources

- BNetzA **BK6-20-160**, Anlage 6: *Netzzugangsregeln zur Ermöglichung einer
  ladevorgangscharfen bilanziellen Energiemengenzuordnung für Elektromobilität*.
- BDEW: *Anwendungshilfe zum Modell 2 zur ladevorgangscharfen bilanziellen
  Energiemengenzuordnungsmöglichkeit*, version 1.3, 1 April 2025.
- BNetzA **BK6-24-174**, Anlage 3: MaBiS, chapter 3.5.
- BDEW EDI@Energy: *Codeliste der Zeitreihentypen*, version 1.1d, 2021.
