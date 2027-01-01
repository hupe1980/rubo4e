//! Domain identifier newtypes for BO4E energy-market entities.
//!
//! Every identifier:
//! - checks its input when it is created, and never panics on it
//! - is a small `Copy` value: no allocation, neither to create nor to pass on
//! - reads as text through `as_str`, `Display`, `Deref<Target = str>`,
//!   `AsRef<str>` and `Borrow<str>`, and compares with a `&str` directly
//! - is created with `new`, `FromStr` or `TryFrom`; where a check digit exists,
//!   `from_base` computes it
//! - reads and writes itself with the `serde` feature, through the same check
//!
//! A value that exists is valid, so `.validate()` has nothing to do for it.
//!
//! ## What each type validates
//!
//! Section numbers refer to the BDEW Anwendungshilfe **"Identifikatoren in der
//! Marktkommunikation"** v1.2 (7 February 2025).
//!
//! | Type | Always validated | Reference |
//! |------|-----------------|-----------|
//! | [`MaloId`] | 11 digits, first digit `1`–`9`, §8.1 check digit | BDEW §3 |
//! | [`MeloId`] | 33 chars, first 2 uppercase ASCII (country code), rest alphanumeric | No checksum defined |
//! | [`Zaehlpunktbezeichnung`] | the same 33 chars — a Zählpunkt that is *not* a Messlokation | MaBiS; BDEW AWH BK6-20-160 §1.6.2 |
//! | [`MarktpartnerId`] | 13 digits — check digit **not** enforced, see below | BDEW §2 |
//! | [`Lokationsbuendelcode`] | 13 digits, §8.1 check digit — *which* Lokationsbündelstruktur | EDI@Energy Codeliste Lokationsbündelstrukturen v1.0 |
//! | [`LokationsbuendelObjektcode`] | 13 digits, §8.1 check digit — *where in it* an object sits | EDI@Energy Codeliste Lokationsbündelstrukturen v1.0 |
//! | [`NeloId`] | Codetyp `'E'` + 9 `[A-Z0-9]` + §8.2 check digit | BDEW §4 (BK6-22-128) |
//! | [`NebeId`] | Codetyp `'F'` + 9 `[A-Z0-9]` + §8.2 check digit | BDEW §5 (BK6-22-300, BK8-22/010-A) |
//! | [`CrId`] | Codetyp `'A'` + 9 `[A-Z0-9]` + §8.2 check digit | BDEW §6.5/§6.6 — Cluster Ressource |
//! | [`SgId`] | Codetyp `'B'` + 9 `[A-Z0-9]` + §8.2 check digit | BDEW §6.4/§6.6 — Steuergruppe |
//! | [`SrId`] | Codetyp `'C'` + 9 `[A-Z0-9]` + §8.2 check digit | BDEW §6.3/§6.6 — Steuerbare Ressource |
//! | [`TrId`] | Codetyp `'D'` + 9 `[A-Z0-9]` + §8.2 check digit | BDEW §6.2/§6.6 — Technische Ressource |
//! | [`PaketId`] | Codetyp `'P9'` + 8 `[A-Z0-9]` + §8.2 check digit | BDEW §7 — Netzbetreiberwechsel |
//! | [`EicCode`] | 16 chars, uppercase alphanumeric + `-` (not in the first two), ENTSO-E check char | ENTSO-E EIC Reference Manual |
//! | [`BilanzkreisId`] | 16-char EIC of object type `'X'` or `'Y'` | MaBiS BK6-06-009, BDEW EIC-Vergabe |
//! | [`BilanzierungsgebietId`] | 16-char EIC restricted to object type `'Y'` (Area) | MABIS BK6-06-009 |
//! | [`ObisCode`] | `[A-B:]C.D[.E][*F]`, each group 0–255 | IEC 62056-61 (C=0 permitted) |
//! | [`Iban`] | structure of its country (registry release 101), MOD 97-10 check digits | ISO 13616 / ISO 7064 |
//! | [`Bic`] | 8 or 11 chars, letters in the country code | ISO 9362 — no checksum defined |
//!
//! ## Helper types beside the identifiers
//!
//! [`EicType`], [`MaloVergabestelle`], [`MpIdAuthority`] and [`ObisComponents`]
//! are read out of an identifier. [`Zaehlpunkt`] adds to a
//! [`Zaehlpunktbezeichnung`] what the text does not say: the [`Zaehlpunktart`].
//!
//! ## The two BDEW check-digit procedures
//!
//! §8.1 is for numeric identifiers, §8.2 (`A`–`Z` count as their ASCII codes) for
//! alphanumeric ones. The arithmetic is the same.
//!
//! [`MarktpartnerId`] enforces neither: it may carry a §8.1 or a GS1/EAN-13 digit,
//! and the leading digits do not reliably tell which. Its docs list the checks.
//!
//! ## Where [`Iban`] and [`Bic`] are *not* used
//!
//! `Zahlungsinformation` keeps both fields as `String`, because invoices often carry
//! a masked IBAN. `Zahlungsinformation::iban_checked()` checks on demand.

// Declared first and with `#[macro_use]` so the identifier macros are in textual
// scope for every module below.
#[macro_use]
mod macros;

mod ascii;
mod ascii_ids;
mod bank;
mod bilanzkreis_id;
mod checksum;
mod eic_code;
mod lokationsbuendel_codes;
mod malo_id;
mod marktpartner_id;
mod melo_id;
pub(crate) mod obis_code;
#[cfg(any(feature = "schemars", feature = "utoipa"))]
pub mod schema;
mod zaehlpunkt;

pub use ascii_ids::{CrId, NebeId, NeloId, PaketId, SgId, SrId, TrId};
pub use bank::{Bic, Iban};
pub use bilanzkreis_id::{BilanzierungsgebietId, BilanzkreisId};
pub use eic_code::{EicCode, EicType};
pub use lokationsbuendel_codes::{LokationsbuendelObjektcode, Lokationsbuendelcode};
pub use malo_id::{MaloId, MaloVergabestelle};
pub use marktpartner_id::{MarktpartnerId, MpIdAuthority};
pub use melo_id::MeloId;
pub use obis_code::{ObisCode, ObisComponents};
pub use zaehlpunkt::{Zaehlpunkt, Zaehlpunktart, Zaehlpunktbezeichnung};
