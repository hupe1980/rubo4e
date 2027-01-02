+++
title = "Identifiers"
description = "Validate German energy-market IDs in Rust: MaLo-ID, MeLo-ID, EIC, OBIS, Marktpartner-ID, NeLo-ID, IBAN and more, with their check-digit rules."
weight = 20
+++

Every identifier of the German energy market is its own type. A value that exists
has been checked, and one kind of ID cannot be passed where another is expected.

```rust
use rubo4e::identifiers::MaloId;

let malo = MaloId::new("41373559241")?;      // or "…".parse(), or from JSON
assert_eq!(malo, "41373559241");             // compares with text
let copy = malo;                             // Copy: no clone, no allocation
println!("{malo} {}", copy.as_str());
```

All of them work the same way:

| | |
|---|---|
| Create | `new`, `FromStr`, `TryFrom<&str>`, `TryFrom<String>`, `Deserialize` (feature `serde`); all run the same check |
| Compute the check digit | `from_base`, where the identifier has one |
| Read | `as_str`, `Display`, `Deref<Target = str>`, `AsRef<str>`, `Borrow<str>`, `Into<String>`, `Serialize` |
| Compare | `==` with `str`, `&str` and `String`, from either side; `Eq`, `Ord`, `Hash` |
| Store | `Copy`, at most 35 bytes, never on the heap |

An ID that no published document defines has no type here. A Tranche is identified by
a MaLo-ID.

## IdentifierError

Every constructor returns the same `#[non_exhaustive]` error:

| Variant | Means |
|---|---|
| `InvalidLength { expected, actual }` | wrong number of characters |
| `InvalidCharacter { position, character }` | a character that is not allowed; `position` is its byte offset in your text |
| `InvalidChecksum` | the check digit does not fit |
| `InvalidFormat { description }` | anything else about the form |
| `WrongEicType { allowed, found }` | a valid EIC of a type this identifier does not accept |

## BDEW check-digit procedures

Chapter 8 of the BDEW Anwendungshilfe **"Identifikatoren in der Marktkommunikation"**
v1.2 (7 February 2025) defines two procedures. They are the *same* arithmetic:

1. Map each character of the base to a number.
2. Sum the values at **odd** positions (1-indexed).
3. Sum the values at **even** positions and multiply by 2.
4. The check digit is the difference from (2) + (3) to the next multiple of 10.
   If the total is already a multiple of 10 the check digit is `0`.

$$\text{check} = \Bigl(10 - \bigl((\textstyle\sum_{i \text{ odd}} v_i + 2 \cdot \sum_{i \text{ even}} v_i) \bmod 10\bigr)\Bigr) \bmod 10$$

The two differ only in step 1:

| § | Name | Character mapping | Used by |
|---|------|-------------------|---------|
| 8.1 | Lok- und Waggon-Kennzeichnungsverfahren | digit → its value | `MaloId`, BDEW-/DVGW-Codenummern |
| 8.2 | ASCII-Verfahren | digit → its value; `A`–`Z` → ASCII code (65–90) | `NeloId`, `NebeId`, `CrId`, `SgId`, `SrId`, `TrId`, `PaketId` |

> **Note on strength.** This procedure catches every swap of two different
> neighbouring digits, but it misses one class of typo: a digit changed by
> exactly 5 at an even position, since that position carries weight 2 and
> `2 · 5 ≡ 0 (mod 10)`. For instance `41373559241` and `46373559241` share a check
> digit. Treat check digits as typo guards, not as proof that an ID was issued.

## MaloId — Marktlokations-ID

**Source:** BDEW §3; BNetzA-Festlegung BK6-16-200 / BK7-16-142  
**Format:** 11 decimal digits  
**Structure:**

| Position | Content | Character set |
|----------|---------|---------------|
| 1 | Vergabestelle — `1`–`3` DVGW, `4`–`9` BDEW | `[1-9]` |
| 2–10 | Automatically assigned body | `[0-9]` |
| 11 | Check digit (§8.1) | `[0-9]` |

**Checksum:** §8.1 Lok- und Waggon-Kennzeichnungsverfahren

The Vergabestelle digit says nothing about the commodity — a MaLo-ID from either
office can identify an electricity Marktlokation, a gas Marktlokation, or a Tranche.

```rust
let malo = MaloId::new("41373559241")?;   // Ok — worked example from BDEW §8.1
let bad  = MaloId::new("41373559242");    // Err(InvalidChecksum)
let bad  = MaloId::new("01373559241");    // Err(InvalidFormat) — Vergabestelle 0 unassigned
let bad  = MaloId::new("123");            // Err(InvalidLength { expected: Exact(11), actual: 3 })
```

### Worked example (BDEW §8.1)

```text
MaLo-ID base:  4 1 3 7 3 5 5 9 2 4
a) odd:        4 + 3 + 3 + 5 + 2       = 17
b) even:      (1 + 7 + 5 + 9 + 4) * 2  = 52
c) sum:        17 + 52                 = 69
d) check:      70 - 69                 = 1   →  41373559241
```

### Utilities

```rust
// Build from a 10-digit base — the check digit is computed and appended.
let malo = MaloId::from_base("4137355924")?;   // → MaloId("41373559241")

// Who issued it.
assert_eq!(malo.vergabestelle(), MaloVergabestelle::Bdew);
```

## MeloId — Messlokations-ID

**Format:** 33 characters  
**Structure:**
- Positions 1–2: ISO 3166-1 alpha-2 country code, uppercase (e.g. `DE`, `AT`, `CH`)
- Positions 3–33: alphanumeric body `[A–Za–z0–9]`  
**Checksum:** none

```rust
let melo = MeloId::new("DE0000123456789012345678901234561")?;
```

`melo.country_code()` gives the first two characters.

## Zaehlpunktbezeichnung — a Zählpunkt that is not a Messlokation

**Source:** MaBiS (BK6-24-174, Anlage 3); BDEW Anwendungshilfe zu BK6-20-160 §1.6.2  
**Format:** the same 33 characters as a [`MeloId`](#meloid-messlokations-id)  
**Checksum:** none defined

MaBiS names several kinds of point with such an ID, and not all are Messlokationen.
The type keeps them apart from a `MeloId`:

```rust
use rubo4e::identifiers::{MeloId, Zaehlpunktbezeichnung};

let zpb = Zaehlpunktbezeichnung::new("DE0000000000000000000000000000042").unwrap();
assert_eq!(zpb.country_code(), "DE");

// A MeLo-ID *is* a Zählpunktbezeichnung — BO4E says so on the field itself.
let melo = MeloId::new("DE0000000000000000000000000000001").unwrap();
let widened = Zaehlpunktbezeichnung::from(melo);

// The reverse is a claim, not a fact, so it is spelled out.
let narrowed = zpb.into_melo_id();
```

The text does not say what kind of point it names.
[`Zaehlpunkt`](@/docs/beyond-the-schema.md#the-zahlpunkt-that-is-not-a-messlokation)
carries the kind beside the ID.

## The §8.2 ASCII-Verfahren family

Seven identifiers share one structure: a fixed Codetyp, an uppercase-alphanumeric
body, and a numeric check digit — 11 characters in total.

| Type | Codetyp | Object | § | Introduced by |
|------|---------|--------|---|---------------|
| `NeloId` | `E` | Netzlokation | 4 | BK6-22-128 |
| `NebeId` | `F` | Netzbereich | 5 | BK6-22-300, BK8-22/010-A |
| `CrId` | `A` | Cluster Ressource | 6.5 | Redispatch 2.0 |
| `SgId` | `B` | Steuergruppe | 6.4 | Redispatch 2.0 |
| `SrId` | `C` | Steuerbare Ressource | 6.3 | Redispatch 2.0 |
| `TrId` | `D` | Technische Ressource | 6.2 | Redispatch 2.0 |
| `PaketId` | `P9` | Paket (Netzbetreiberwechsel) | 7 | — |

The Paket-ID is the one variation: §7.2 fixes **two** leading characters — `P` for
"Paket" and `9` for BDEW/Strom — leaving an 8-character body.

Every type in the family exposes the same API:

```rust
// Validate a complete identifier.
let nelo = NeloId::new("E0000000019")?;

// Or build from the base and let the check digit be derived.
let nelo = NeloId::from_base("E000000001")?;   // → NeloId("E0000000019")

assert_eq!(NeloId::CODETYP, "E");

// Same shape for every other member.
let tr    = TrId::from_base("D000000001")?;    // → TrId("D0000000010")
let sr    = SrId::from_base("C000000001")?;    // → SrId("C0000000011")
let nebe  = NebeId::from_base("F000000001")?;  // → NebeId("F0000000018")
let paket = PaketId::from_base("P900000001")?; // → PaketId("P9000000010")
```

The Codetyp is enforced, so the types cannot be confused with one another or with
identifiers from a different family:

```rust
assert!(NeloId::new("D0000000010").is_err());      // that is a TrId
assert!(NeloId::new("10YDE-EON------1").is_err()); // that is an EicCode
assert!(PaketId::from_base("P800000001").is_err()); // §7.2 fixes position 2 to '9'
```

> **Note:** Do not confuse `NeloId` with `EicCode`. EIC codes (16 chars, e.g.
> `10YDE-EON------1`) identify areas and parties; that one is a Regelzone, as in
> `Marktlokation.regelzone`. A NeLo-ID identifies the grid location itself.

## EicCode — Energy Identification Code

**Source:** ENTSO-E EIC Reference Manual  
**Format:** 16 characters  
**Structure:**

| Position | Content |
|----------|---------|
| 1–2 | Local Issuing Office (LIO) identifier, `[A-Z0-9]` |
| 3 | EIC type character — one of `A`, `T`, `V`, `W`, `X`, `Y`, `Z` |
| 4–15 | LIO-assigned body, `[A-Z0-9-]` |
| 16 | Check character |

### Check-character algorithm

1. Map each character to a value: `0`–`9` → 0–9, `A`–`Z` → 10–35, `-` → 36.
2. Weight position *i* (0-indexed, over the first 15 characters) by `16 - i`,
   i.e. weights 16, 15, …, 2, and sum the products.
3. `check_value = 36 - ((sum - 1) mod 37)`.
4. Map `check_value` back to a character. A result of 36 would be `-`, which
   ENTSO-E prohibits as a check character; `from_base` refuses such prefixes.

### Object type (position 3)

Position 3 encodes the ENTSO-E **object type**. There are exactly seven, and
`EicCode` rejects anything else at construction, so `eic_type()` is total.

| Char | `EicType` | Meaning |
|------|-----------|---------|
| `A` | `Substation` | Substation |
| `T` | `Tieline` | Tie line between two areas |
| `V` | `Location` | Physical location |
| `W` | `ResourceObject` | Resource object (generation/consumption unit) |
| `X` | `Party` | Market participant, and a company's first Bilanzkreis |
| `Y` | `Area` | Area or domain: control areas, Bilanzierungsgebiete, Bilanzkreise since 2018 |
| `Z` | `MeasurementPoint` | Measurement point |

In Germany, ECS issues EICs for BDEW under the `11` prefix. The object type alone
does not name a market role; see [BilanzkreisId](#bilanzkreisid-and-bilanzierungsgebietid).

```rust
// Real ENTSO-E control-area code.
let eic = EicCode::new("10YDE-EON------1")?;  // TenneT TSO
assert_eq!(eic.eic_type(), EicType::Area);

// A company's first Bilanzkreis is a party code.
assert_eq!(EicCode::new("11XSUEDWESTSTRO8")?.eic_type(), EicType::Party);

// Build the whole code from its first 15 characters.
assert_eq!(EicCode::from_base("10YDE-EON------")?, "10YDE-EON------1");
```

> EIC codes can be looked up in the [ENTSO-E EIC browser](https://www.entsoe.eu/data/energy-identification-codes-eic/).

## ObisCode — OBIS Identification Code

**Format:** `[A-B:]C.D[.E][*F]`  
**Structure:**

```
A = medium (1 = electricity, 6 = heat, 7 = gas, 8 = water)  [optional]
B = channel (0 = total)                   [optional, requires A]
C = physical quantity (0 = general metering group per IEC 62056-61; 1 = active energy fwd, …)
D = measurement type
E = tariff                                [optional]
F = billing period; *F reset automatically, &F reset by hand  [optional]
```

`C = 0` is **permitted** — it identifies the general metering data group per IEC 62056-21
§5.4 and IEC 62056-61 §4.2 (status, date/time, administrative objects).

Every value group is a **single octet** (0–255) per IEC 62056-61 §4, so `256` and
above are rejected rather than silently accepted as a wider integer.

Leading zeros are dropped (`01.08` → `1.8`), so two spellings of one code are
equal. The separator before F is kept, because `*` and `&` mean different things.

```rust
let obis = ObisCode::new("1-0:1.8.1")?;   // electricity, active energy forward, tariff 1
let obis = ObisCode::new("7-0:3.1.0")?;   // gas, volume
let bad  = ObisCode::new("not-an-obis");  // Err(InvalidFormat { … })
let bad  = ObisCode::new("1-0:1.8.256");  // Err: value groups are octets

assert_eq!(ObisCode::new("01-00:01.08.00")?, "1-0:1.8.0");
assert_ne!(ObisCode::new("1.8.1&255")?, ObisCode::new("1.8.1*255")?);
assert!(ObisCode::new("1.8.1&255")?.components().manual_reset);

let parts = ObisCode::new("1-0:1.8.0*255")?.components();
assert_eq!((parts.a, parts.b, parts.c, parts.d, parts.e, parts.f),
           (Some(1), Some(0), 1, 8, Some(0), Some(255)));

// The form of an EDIFACT PIA item number has no F.
assert_eq!(ObisCode::new("1-0:1.8.0*255")?.to_pia_string(), "1-0:1.8.0");
```

## MarktpartnerId — Marktpartner-ID (MP-ID)

**Source:** BDEW §2  
**Format:** 13 decimal digits  
**Checksum:** not enforced at construction — see below

An MP-ID identifies a market participant in one role and one commodity. It is a
BDEW-Codenummer (electricity), a DVGW-Codenummer (gas), or a GS1 Global Location
Number.

| Prefix | Issued by | NAD DE3055 | UNB DE0007 |
|--------|-----------|-----------|------------|
| `99…`  | BDEW (Strom) | `"293"` | `"500"` |
| `98…`  | DVGW (Gas)   | `"332"` | `"502"` |
| other  | GS1 (GLN)    | `"9"`   | `"14"`  |

### Why the check digit is not enforced by `new`

BDEW §2.3 specifies **two different** procedures depending on origin: BDEW- and
DVGW-Codenummern use §8.1, while a GS1-issued GLN uses the GS1/EAN-13 procedure
(weights `1, 3, 1, 3, …`). The two disagree, and the leading digits do not reliably
separate them — codes predating the `98`/`99` convention are still in circulation
and validate under §8.1 despite other prefixes. DB Energie's published Bahnstrom
MP-IDs, for example, all begin `19` and all satisfy §8.1.

Enforcing either procedure by default would reject valid production identifiers, so
`new` validates only what is unambiguous. Check digits are available on demand:

```rust
let mp = MarktpartnerId::new("9900357000003")?;

assert!(mp.has_valid_bdew_check_digit());   // §8.1
assert!(!mp.has_valid_gln_check_digit());   // GS1/EAN-13

// Accept only if one of the two procedures matches — useful at an ingest boundary.
assert!(MarktpartnerId::new_checked("9900357000003").is_ok());  // §8.1
assert!(MarktpartnerId::new_checked("4006381333931").is_ok());  // EAN-13
assert!(MarktpartnerId::new_checked("9900357000000").is_err()); // neither

// Build from a 12-digit base using §8.1.
assert_eq!(MarktpartnerId::from_base("990035700000")?.as_ref(), "9900357000003");
```

### Classification and EDIFACT agency codes

```rust
let mp = MarktpartnerId::new("9900357000003")?;

assert_eq!(mp.authority(), MpIdAuthority::Bdew);

// EDIFACT NAD segment: NAD+MS+<id>::293
assert_eq!(mp.authority().nad_agency_code(), "293");

// EDIFACT UNB header: UNB+UNOC:3+<id>:500+...
assert_eq!(mp.authority().unb_agency_code(), "500");

// The codes also live on the enum, for use without a concrete ID.
assert_eq!(MpIdAuthority::Dvgw.nad_agency_code(), "332");
```

An MP-ID is text, also where a partner sends it as a JSON number. Read such a
field as a number and decide yourself what a missing leading zero means; rubo4e
does not add digits that were not sent.

## Lokationsbuendelcode and LokationsbuendelObjektcode

**Source:** EDI@Energy / BDEW, *"Codeliste der Lokationsbündelstrukturen"* v1.0
(31 March 2023, applicable from 1 October 2024)  
**Format:** 13 decimal digits  
**Checksum:** §8.1 check digit at position 13 — the same arithmetic as a MaLo-ID

The two codes that carry a Lokationsbündelstruktur: *which* structure a
Netzanschluss has, and *where in it* one object sits.

```rust
use rubo4e::identifiers::{Lokationsbuendelcode, LokationsbuendelObjektcode};

let struktur = Lokationsbuendelcode::new("9992000000026").unwrap();
assert_eq!(struktur.to_grouped_string(), "9992 00000 002 6");   // as printed

let objekt = LokationsbuendelObjektcode::from_base("999200000101").unwrap();
assert_eq!(objekt, "9992000001016");
```

The check digit is always enforced, and the two are separate types, so one cannot take
the place of the other. What a code means is on
[Lokationsbündel](@/docs/lokationsbuendel.md).

## BilanzkreisId and BilanzierungsgebietId

**Source:** ENTSO-E EIC Reference Manual, BDEW-AWH EIC-Vergabe V1.0 (§3.5, §3.6), MaBiS BK6-06-009  
**Format:** 16-character EIC code  
**Checksum:** ENTSO-E check character at position 16 (same algorithm as [`EicCode`])

| Type | Accepts | Role |
|------|---------|------|
| `BilanzkreisId` | `X` or `Y` | Bilanzkreis (electricity balance group) |
| `BilanzierungsgebietId` | `Y` | Bilanzierungsgebiet (balancing area) |

A company's first balance group is its `X` code (EIC function "Balance
Responsible Party"). Further groups got `X` codes until 31 May 2018 and get `Y`
codes with EIC function "Balance Group" since 1 June 2018. A Bilanzierungsgebiet
is a `Y` code with EIC function "Metering Grid Area".

So a `Y` code can be either. Its registered EIC function decides, and the code
does not carry it: both types accept a `Y` code, and only the EIC registry tells
the roles apart. The two Rust types still stop one role from being passed where
the other is expected.

Each type exposes `EIC_TYPES`, and each value its `eic_type()`. Any other object
type fails with `IdentifierError::WrongEicType`, which you can match.

```rust
// Build from a 15-character prefix; the check character is computed for you.
let bk = BilanzkreisId::from_base("11XSUEDWESTSTRO")?;   // → "11XSUEDWESTSTRO8"
assert_eq!(bk.eic_type(), EicType::Party);

// A balance group registered since June 2018 is a Y code.
let since_2018 = BilanzkreisId::new("11YBK-BEISPIEL-1")?;  // synthetic
assert_eq!(since_2018.eic_type(), EicType::Area);

// Widening to EicCode is infallible; narrowing back is checked.
let eic: EicCode = bk.into();
assert_eq!(BilanzkreisId::try_from(eic)?, bk);

// A balancing area never accepts an X code.
let err = BilanzierungsgebietId::new("11XSUEDWESTSTRO8").unwrap_err();
assert!(matches!(err, IdentifierError::WrongEicType { found: EicType::Party, .. }));
```

`StandorteigenschaftenStrom.bilanzierungsgebiet_eic` is generated as a
`BilanzierungsgebietId`: the schema calls it "Die EIC-Nummer des
Bilanzierungsgebietes".

`Bilanzierung.bilanzkreis` stays a `String`. The schema does not describe it, and
gas balance groups are not EICs: Trading Hub Europe numbers them `THE0BFH…`. A
gas `Bilanzierung` therefore decodes, and `Bilanzierung::bilanzkreis_checked()`
returns the `BilanzkreisId` for electricity.

## Iban and Bic — SEPA bank identifiers

**Source:** ISO 13616 (IBAN), ISO 9362 (BIC)
**Checksum:** IBAN — ISO 7064 MOD-97-10. BIC — none defined by the standard.

An IBAN's check digits catch every wrong digit and every swap of two neighbouring
digits.

```rust
use rubo4e::identifiers::{Bic, Iban};

// Grouping spaces and lowercase normalise away — a value pasted from a bank
// statement parses.
let iban = Iban::new("de89 3704 0044 0532 0130 00").unwrap();
assert_eq!(iban.as_ref(), "DE89370400440532013000");   // wire form
assert_eq!(iban.to_grouped_string(), "DE89 3704 0044 0532 0130 00"); // print form

// German IBANs split into their Bundesbank parts.
assert_eq!(iban.country_code(), "DE");
assert_eq!(iban.bankleitzahl(), Some("37040044"));
assert_eq!(iban.kontonummer(), Some("0532013000"));

// A transposed digit fails the MOD-97 check.
assert!(Iban::new("DE89370400440532013090").is_err());

let bic = Bic::new("GENODEF1S04").unwrap();
assert_eq!(bic.party_prefix(), "GENO");
assert_eq!(bic.country_code(), "DE");
assert_eq!(bic.branch_code(), Some("S04"));
assert!(bic.is_passive());        // party suffix ending in 1
assert!(!bic.is_head_office());   // …and not the XXX / 8-char head office
```

The structure of each country is enforced: length, and digits or letters in each
place. A German IBAN with 21 characters, or with a letter in the Bankleitzahl, is
refused here and not by the bank. The table holds the 89 countries of IBAN registry
release 101. A country missing from it is checked by length range and check
digits only, because the registry grows. Check digits `00`, `01` and `99`, which
the procedure never produces, are refused.

A BIC may have digits in its first four characters (ISO 9362:2014).

### These two fields stay `String` on the generated struct

Invoices often carry a **masked** IBAN such as `DE89 **** **** 3000`. With a checked
type, that would make the whole `Rechnung` unreadable. Check on demand instead:

```rust
let z: Zahlungsinformation = todo!();

match z.iban_checked() {
    None            => { /* no IBAN stated */ }
    Some(Ok(iban))  => { /* verified */ }
    Some(Err(e))    => { /* stated but invalid — masked, mistyped, truncated */ }
}
```

See [Semantic Field Typing](@/docs/generator.md#semantic-field-typing) for the
general rule.

## Serialization

All identifiers serialize as plain JSON strings (no wrapper object):

```json
{ "marktlokationsId": "51238696781" }
```

Deserialization runs the same validation as `new`.

## Using Identifiers as Map Keys

All identifiers implement `Hash + Eq + Ord`, so they key a `HashMap` and a
`BTreeMap` alike:

```rust
use std::collections::HashMap;
let mut map: HashMap<MaloId, Vertrag> = HashMap::new();
```

A lookup takes plain text:

```rust
map.insert(MaloId::new("41373559241")?, vertrag);
assert!(map.contains_key("41373559241"));
```

For `ObisCode` the key is the **canonical** spelling: look up `"1-0:1.8.0"`, not
`"01-00:01.08.00"`. Both build the same value, but only the canonical form is the
string it borrows as.
