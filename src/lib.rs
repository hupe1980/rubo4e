#![forbid(unsafe_code)]
#![warn(missing_docs, clippy::all)]
#![cfg_attr(docsrs, feature(doc_cfg))]

//! # rubo4e
//!
//! [BO4E](https://www.bo4e.de/) for Rust: the data model of the German energy
//! market, generated from the official JSON Schema, with market identifiers that
//! verify their own check digits.
//!
//! ```
//! use rubo4e::identifiers::MaloId;
//!
//! assert!(MaloId::new("41373559241").is_ok());
//! assert!(MaloId::new("41373559242").is_err());   // wrong check digit
//! ```
//!
//! ## Feature gates
//!
//! | Feature        | Default | Description                                                    |
//! |----------------|---------|----------------------------------------------------------------|
//! | `identifiers`  | ✓       | Identifier types (`MaloId`, `EicCode`, `ObisCode`, …) + serde  |
//! | `serde`        | ✓       | Serde derives                                                  |
//! | `json`         |         | Reading and writing documents, and keeping fields the schema does not define; implies `versioned` |
//! | `time`         |         | `time` crate for timestamps; also `utoipa/time`                |
//! | `decimal`      |         | `rust_decimal::Decimal` for amounts/prices (see note below); implies `serde`; also `schemars/rust_decimal1` and `utoipa/decimal` |
//! | `builder`      |         | `typed-builder` derives with `setter(into)`; implies `versioned` |
//! | `validate`     |         | `garde` validation                                             |
//! | `schemars`     |         | JSON Schema generation                                         |
//! | `utoipa`       |         | `utoipa` OpenAPI integrations                                  |
//! | `versioned`    |         | Expose the versioned schema module (`v202607`)                 |
//!
//! ## Where to start
//!
//! | You want to | Look at |
//! |---|---|
//! | Read or write a BO4E payload | [`current`], [`json::Bo4eJsonExt`] |
//! | Reject a payload that carries an out-of-schema value | [`Bo4eStrict`], [`Bo4eEnum`] |
//! | Check that a document you produced uses only fields BO4E defines | [`json::Bo4eExtensions`] |
//! | Check a market identifier | [`identifiers`] |
//! | Read a Lokationsbündelstruktur, or check one | [`lokationsbuendel`] |
//! | Carry something BO4E does not model | [`zusatz_attribut`] |
//! | Check a document against BO4E's own rules | [`validation`] |
//! | Work with a `Lastgang`, `Zeitreihe` or `Zaehlwerk` | [`timeseries`] |
//! | Convert between units, or turn power into energy | [`units`] |
//!
//! ## Feature-conditional field types (`decimal` and `time`)
//!
//! Enabling `decimal` or `time` **changes the Rust type** of certain fields, so
//! code written against one configuration may not compile under the other:
//!
//! | Feature   | Without           | With                                                   |
//! |-----------|-------------------|--------------------------------------------------------|
//! | `decimal` | `Option<String>`  | `Option<rust_decimal::Decimal>`                        |
//! | `time`    | `Option<String>`  | `Option<time::OffsetDateTime>` / `Option<time::Date>`  |
//!
//! The string fallback keeps the value's lexical form, so nothing is lost.
//!
//! Decimal fields read a JSON number as well as a JSON string, because BO4E
//! producers use both — but only the string spelling is exact.
//!
//! ## `Eq` and `Hash` on generated structs
//!
//! Generated structs always derive `PartialEq`, and additionally `Eq + Hash`
//! **when `json` is off** — so a BO can key a `HashMap`. `serde_json::Value`
//! blocks both, and it appears twice with `json` on: in `LimitedExtensionMap` and
//! as `ZusatzAttribut::wert`. Generated **enums** are always `Eq + Ord + Hash`.
//!
//! For content-addressed equality under any feature set, compare
//! `to_json_canonical()` from [`json::Bo4eJsonExt`].
//!
//! ## Identifiers without the schema
//!
//! `default = ["identifiers"]` gives the identifier newtypes and `serde`, with no
//! versioned-schema overhead. Every identifier provides `Display`, `FromStr`,
//! `TryFrom`, `AsRef<str>`, `Borrow<str>` and `Deref<Target = str>` unfeatured —
//! the minimum an EDIFACT encoder needs.
//!
//! ```toml
//! rubo4e = { version = "...", default-features = false, features = ["identifiers"] }
//! ```

/// Error types returned by identifier construction.
pub mod error;
pub mod identifiers;

pub mod lokationsbuendel;

#[cfg(feature = "json")]
#[cfg_attr(docsrs, doc(cfg(feature = "json")))]
pub mod json;

/// The fields of a struct that BO4E does not define. Empty without `json`.
#[cfg(feature = "json")]
#[cfg_attr(docsrs, doc(cfg(feature = "json")))]
pub use json::extension::LimitedExtensionMap;

/// Stands in without `json`, so that generated structs need no `#[cfg]`.
#[cfg(not(feature = "json"))]
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[doc(hidden)]
pub struct LimitedExtensionMap;

#[cfg(feature = "validate")]
#[cfg_attr(docsrs, doc(cfg(feature = "validate")))]
pub mod validation;

#[cfg(all(feature = "schemars", feature = "versioned"))]
mod schema_helpers;

#[cfg(all(feature = "time", feature = "serde"))]
mod time_serde;

/// Time-of-day parsing for BO4E's `format: "time"` fields.
///
/// `Zeitraum.startuhrzeit`, `.enduhrzeit`, and `Umschaltzeit.umschaltzeit` carry
/// a UTC offset (`"18:00:00+01:00"`), which no `time` type holds alongside a
/// time of day — so the fields stay `String` and this reads them.
#[cfg(feature = "time")]
#[cfg_attr(docsrs, doc(cfg(feature = "time")))]
pub mod offset_time;

/// ISO 8601 duration parsing for BO4E's `dauer` fields.
///
/// `Zeitraum.dauer` is a string like `"P1DT30H4S"` that neither `serde` nor
/// `time` parses. Years and months are refused rather than approximated — see
/// the module docs.
#[cfg(feature = "time")]
#[cfg_attr(docsrs, doc(cfg(feature = "time")))]
pub mod iso8601_duration;

#[cfg(all(feature = "serde", feature = "versioned"))]
mod decimal_serde;

#[cfg(feature = "versioned")]
mod enums;
#[cfg(feature = "versioned")]
pub use enums::UnknownValue;

/// Strict-decoding support: reject out-of-schema (`Unknown`) enum values anywhere
/// in a deserialized payload. See [`Bo4eStrict`] and [`strict::StrictError`].
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub mod strict;

// Generator output.  Run `just generate` to populate or refresh it.
#[cfg(feature = "versioned")]
#[allow(missing_docs)]
mod generated;

#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub mod convenience;

#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub mod units;

#[cfg(all(feature = "versioned", feature = "time"))]
#[cfg_attr(docsrs, doc(cfg(all(feature = "versioned", feature = "time"))))]
pub mod timeseries;

#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub mod zusatz_attribut;

/// BO4E schema v202607 types.
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub mod v202607 {
    pub use crate::generated::v202607::*;
}

/// The latest stable BO4E schema series this crate ships — currently `v202607`.
///
/// Use a version module such as [`v202607`] to stay on one series.
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub mod current {
    pub use crate::generated::v202607::*;
}

/// The `_typ` discriminant, as constants — implemented by every generated BO
/// **and** COM.
///
/// BO4E pins each schema's `_typ` with a `const`, and this exposes it without a
/// value, so a gate at a wire boundary can read the discriminant of a type it
/// only knows generically:
///
/// ```
/// use rubo4e::{current::{Adresse, Marktlokation}, Bo4eTyped};
///
/// fn wire_typ<T: Bo4eTyped>() -> &'static str { T::TYP_WIRE }
///
/// assert_eq!(wire_typ::<Marktlokation>(), "MARKTLOKATION");   // a BO
/// assert_eq!(wire_typ::<Adresse>(), "ADRESSE");               // a COM
/// ```
///
/// [`Bo4eObject`] and [`Bo4eComponent`] narrow this to the Geschäftsobjekte and
/// the components; bind [`Typ`](Bo4eTyped::Typ) through either when you need the
/// discriminant as its own enum rather than as a string.
///
/// Every generated struct implements it except `ZusatzAttribut`, the one BO4E
/// schema that declares no `_typ`. Sealed: not implementable outside this crate.
///
/// # Not `dyn`-compatible
///
/// Associated constants make a trait dyn-incompatible. For a heterogeneous
/// collection of BOs use [`AnyBo`](crate::current::AnyBo), the sum type over
/// exactly [`Bo4eObject`]'s implementors — it carries the same facts and is
/// `Clone + PartialEq + Serialize + Deserialize` besides.
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub trait Bo4eTyped: bo4e_typed_sealed::Sealed {
    /// The discriminant enum this type's `_typ` draws from — `BoTyp` for a
    /// Geschäftsobjekt, `ComTyp` for a component.
    ///
    /// An associated type, so one trait definition serves every schema version
    /// while each version's enums stay strongly typed.
    type Typ: Bo4eEnum;

    /// The [`Typ`](Bo4eTyped::Typ) discriminant for **this Rust type** — the
    /// value the BO4E schema pins with a `const`.
    ///
    /// Not the `_typ` a payload carried. A `Marktlokation` decoded from
    /// `{"_typ":"VERTRAG", …}` is still a `Marktlokation`, and a `match` on the
    /// discriminant must not take the branch the sender named. The `typ` field
    /// stays public for the payload's own claim, so comparing the two finds a
    /// payload whose discriminant disagrees with the type it was read into:
    ///
    /// ```
    /// # #[cfg(feature = "json")] {
    /// use rubo4e::{current::{BoTyp, Marktlokation}, Bo4eTyped};
    ///
    /// let body = r#"{"_typ":"VERTRAG","marktlokationsId":"51238696781"}"#;
    /// let malo: Marktlokation = serde_json::from_str(body).unwrap();
    ///
    /// assert_eq!(Marktlokation::TYP, BoTyp::Marktlokation);   // what it *is*
    /// assert_eq!(malo.typ, Some(BoTyp::Vertrag));             // what it *claimed*
    /// # }
    /// ```
    ///
    /// To dispatch on what a payload says it is, decode
    /// [`AnyBo`](crate::current::AnyBo).
    const TYP: Self::Typ;

    /// The `_typ` wire string for this type (e.g. `"MARKTLOKATION"`).
    ///
    /// The same value as `Self::TYP.as_wire()`, without needing [`Bo4eEnum`] in
    /// scope or the concrete discriminant enum in the bound.
    const TYP_WIRE: &'static str;

    /// The exact BO4E schema release this type was generated from, in the
    /// spelling the `_version` wire field carries (e.g. `"202607.1.0"`).
    ///
    /// No `v`: BO4E prefixes its git tags with one, the value inside a payload
    /// never has it, so this compares against a `_version` read off a message
    /// directly.
    ///
    /// **Do not dispatch on it.** BO4E ships patch releases inside a series, so
    /// a producer one patch ahead sends `"202607.2.0"` and an equality match
    /// rejects a payload this module handles. Match on
    /// [`SCHEMA_SERIES`](Bo4eTyped::SCHEMA_SERIES) instead.
    const SCHEMA_VERSION: &'static str;

    /// The schema **series** — the `YYYYMM` prefix of the release, e.g.
    /// `"202607"`.
    ///
    /// The granularity at which this crate exposes a module, and the right key
    /// for version dispatch: every release within a series deserializes into the
    /// same types.
    ///
    /// ```
    /// use rubo4e::{current::Rechnung, Bo4eTyped};
    ///
    /// let incoming = "202607.4.0";   // a sender's own `_version`
    /// assert_eq!(incoming.split('.').next(), Some(Rechnung::SCHEMA_SERIES));
    /// ```
    const SCHEMA_SERIES: &'static str;

    /// Returns [`TYP_WIRE`](Bo4eTyped::TYP_WIRE).
    fn typ_wire(&self) -> &'static str {
        Self::TYP_WIRE
    }

    /// Returns [`SCHEMA_VERSION`](Bo4eTyped::SCHEMA_VERSION).
    fn schema_version(&self) -> &'static str {
        Self::SCHEMA_VERSION
    }

    /// Returns [`SCHEMA_SERIES`](Bo4eTyped::SCHEMA_SERIES).
    fn schema_series(&self) -> &'static str {
        Self::SCHEMA_SERIES
    }
}

/// Marks a generated **Geschäftsobjekt** — the BO4E types that stand on their
/// own as a message payload.
///
/// Everything it carries comes from [`Bo4eTyped`]; this narrows the set, and
/// pins [`Typ`](Bo4eTyped::Typ) to `BoTyp`:
///
/// ```
/// use rubo4e::{current::{BoTyp, Lastgang, Vertrag}, Bo4eObject};
///
/// // The type alone is enough; no value is needed.
/// fn discriminant_of<T: Bo4eObject<Typ = BoTyp>>() -> BoTyp { T::TYP }
///
/// assert_eq!(discriminant_of::<Vertrag>(), BoTyp::Vertrag);
/// assert_eq!(discriminant_of::<Lastgang>(), BoTyp::Lastgang);
/// ```
///
/// Sealed: not implementable outside this crate.
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub trait Bo4eObject: Bo4eTyped + bo4e_object_sealed::Sealed {}

/// Marks a generated **component** (COM) — the BO4E types that appear nested
/// inside a Geschäftsobjekt rather than on their own.
///
/// The counterpart of [`Bo4eObject`], with [`Typ`](Bo4eTyped::Typ) pinned to
/// `ComTyp`: `fn f<T: Bo4eComponent<Typ = ComTyp>>()` takes `Adresse` and
/// `Betrag` the way the example there takes `Vertrag` and `Lastgang`.
///
/// Sealed: not implementable outside this crate.
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub trait Bo4eComponent: Bo4eTyped + bo4e_component_sealed::Sealed {}

#[cfg(feature = "versioned")]
#[doc(hidden)]
pub mod bo4e_typed_sealed {
    /// Sealing supertrait for [`crate::Bo4eTyped`].
    pub trait Sealed {}
}

#[cfg(feature = "versioned")]
#[doc(hidden)]
pub mod bo4e_object_sealed {
    /// Sealing supertrait for [`crate::Bo4eObject`].
    pub trait Sealed {}
}

#[cfg(feature = "versioned")]
#[doc(hidden)]
pub mod bo4e_component_sealed {
    /// Sealing supertrait for [`crate::Bo4eComponent`].
    pub trait Sealed {}
}

/// What every generated BO4E enum offers, for code generic over the enum.
///
/// Reading an enum never fails on an unknown value. It becomes `Unknown`, which
/// carries the text and is written back unchanged. Where an unknown value must
/// be refused, use [`from_wire`](Bo4eEnum::from_wire) or `str::parse` on one
/// value, and [`Bo4eStrict`] on a document.
///
/// ```
/// use rubo4e::{current::Zaehlertyp, Bo4eEnum};
///
/// assert_eq!(Zaehlertyp::from_wire("WASSERZAEHLER"), Ok(Zaehlertyp::Wasserzaehler));
/// assert!(Zaehlertyp::from_wire("FUTURE").is_err());
///
/// let newer = Zaehlertyp::from_wire_lenient("FUTURE");
/// assert!(newer.is_unknown());
/// assert_eq!(newer.as_wire(), "FUTURE");
/// ```
///
/// `Ord` follows the order of the schema, with `Unknown` last. It is not a
/// business ranking, and a schema release may change it, so do not store it.
///
/// Sealed: not implementable outside this crate.
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub trait Bo4eEnum: bo4e_enum_sealed::Sealed + Clone + Sized + 'static {
    /// Every value the schema defines, in schema order.
    const VARIANTS: &'static [Self];

    /// The number of values the schema defines.
    const COUNT: usize;

    /// The wire text of this value.
    fn as_wire(&self) -> &str;

    /// Reads a wire value, refusing one the schema does not define.
    ///
    /// # Errors
    /// [`UnknownVariant`](crate::error::UnknownVariant), which carries the value.
    fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant>;

    /// Reads a wire value, keeping one the schema does not define as `Unknown`.
    fn from_wire_lenient(s: &str) -> Self;

    /// Whether the schema does not define this value.
    fn is_unknown(&self) -> bool;

    /// Whether the schema defines this value.
    fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}

#[cfg(feature = "versioned")]
#[doc(hidden)]
pub mod bo4e_enum_sealed {
    /// Sealing supertrait for [`crate::Bo4eEnum`].
    ///
    /// Only generated enum types carry this impl.  External crates cannot
    /// implement `Bo4eEnum` because `Sealed` is not accessible outside `rubo4e`.
    pub trait Sealed {}
}

/// Finds every value in a document that the schema does not define.
///
/// Implemented by every generated BO, COM and enum and by `AnyBo`. Reading keeps
/// unknown values, so a boundary that must refuse them asks here:
///
/// ```
/// # #[cfg(feature = "json")] {
/// use rubo4e::{current::Messlokation, json::Bo4eJsonExt, Bo4eStrict};
///
/// let melo = Messlokation::from_json(r#"{"sparte":"PLASMA"}"#).unwrap();
/// let error = melo.ensure_known_enums().unwrap_err();
/// assert_eq!(error.paths(), ["sparte"]);
/// # }
/// ```
///
/// A `_typ` that names another type than the one it was read as counts too.
///
/// This checks values. A *field* the schema does not define is found by
/// [`Bo4eExtensions::ensure_no_extension_data`](crate::json::Bo4eExtensions::ensure_no_extension_data).
///
/// Not sealed: a type that wraps BO4E types can implement it and join the walk.
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub trait Bo4eStrict {
    /// Appends every unknown value in `self` to `out`. `path` is where `self`
    /// sits in the document, [`Path::Root`](strict::Path::Root) for the document.
    ///
    /// For composing the walk; to run it, use
    /// [`ensure_known_enums`](Bo4eStrict::ensure_known_enums).
    fn collect_unknown_enums(
        &self,
        path: &strict::Path<'_>,
        out: &mut Vec<strict::UnknownEnumValue>,
    );

    /// Refuses a document that holds a value the schema does not define.
    ///
    /// # Errors
    /// [`StrictError`](strict::StrictError), which lists every such value.
    fn ensure_known_enums(&self) -> Result<(), strict::StrictError> {
        let mut found = Vec::new();
        self.collect_unknown_enums(&strict::Path::Root, &mut found);
        if found.is_empty() {
            Ok(())
        } else {
            Err(strict::StrictError { found })
        }
    }
}

/// Re-exports the most commonly used traits and every identifier type.
///
/// | Feature | Brings in |
/// |---|---|
/// | always | every identifier type and [`IdentifierError`](crate::error::IdentifierError) |
/// | `versioned` | [`Bo4eTyped`], [`Bo4eObject`], [`Bo4eComponent`], [`Bo4eEnum`], [`Bo4eStrict`], [`Dimension`](crate::units::Dimension), [`LokationsbuendelExt`](crate::lokationsbuendel::LokationsbuendelExt), [`LokationsbuendelObjekt`](crate::lokationsbuendel::LokationsbuendelObjekt) , [`ZusatzAttributeExt`](crate::zusatz_attribut::ZusatzAttributeExt) |
/// | `json` | [`Bo4eJsonExt`](crate::json::Bo4eJsonExt), [`Bo4eExtensionData`](crate::json::Bo4eExtensionData), [`Bo4eExtensions`](crate::json::Bo4eExtensions) |
/// | `validate` | [`Validate`](garde::Validate), [`Validated`](crate::validation::Validated), the report helpers |
/// | `+ decimal` | [`WertExt`](crate::convenience::WertExt), [`PreisstaffelSliceExt`](crate::convenience::PreisstaffelSliceExt) |
/// | `+ time` | [`Bo4eTimeSeries`](crate::timeseries::Bo4eTimeSeries), [`IntervalReading`](crate::timeseries::IntervalReading) |
///
/// Not the generated BO/COM types: those are version-scoped, and
/// `use rubo4e::current::*` is the import that says which series you meant.
///
/// `tests/prelude_surface.rs` guards the identifier row.
pub mod prelude {
    pub use crate::error::{IdentifierError, LengthExpectation, UnknownVariant};
    /// Every identifier type, plus the helper types that sit beside them — the
    /// enums an accessor returns (`EicType`, `MpIdAuthority`, …) and
    /// [`Zaehlpunktart`], which classifies an
    /// ID that cannot classify itself. Includes the whole BDEW Ressourcen-ID
    /// family, so there is no set of four to remember as missing.
    pub use crate::identifiers::{
        Bic, BilanzierungsgebietId, BilanzkreisId, CrId, EicCode, EicType, Iban,
        LokationsbuendelObjektcode, Lokationsbuendelcode, MaloId, MaloVergabestelle,
        MarktpartnerId, MeloId, MpIdAuthority, NebeId, NeloId, ObisCode, ObisComponents, PaketId,
        SgId, SrId, TrId, Zaehlpunkt, Zaehlpunktart, Zaehlpunktbezeichnung,
    };

    /// Uniform enum introspection + strict parsing (`VARIANTS`, `from_wire`, …).
    #[cfg(feature = "versioned")]
    pub use crate::Bo4eEnum;

    /// Recursive strict-decode check (`ensure_known_enums`).
    #[cfg(feature = "versioned")]
    pub use crate::Bo4eStrict;

    /// The trait providing `.validate()`, re-exported so callers do not need a
    /// direct `garde` dependency just to run the derived rules.
    #[cfg(feature = "validate")]
    pub use garde::Validate;

    #[cfg(feature = "validate")]
    pub use crate::validation::Validated;

    #[cfg(feature = "validate")]
    pub use crate::validation::{report_errors, ValidationFailure};

    #[cfg(feature = "json")]
    pub use crate::json::Bo4eExtensionData;

    /// Recursive check for fields BO4E does not define — the counterpart of
    /// [`Bo4eStrict`], which checks values.
    #[cfg(all(feature = "json", feature = "versioned"))]
    pub use crate::json::Bo4eExtensions;

    #[cfg(feature = "json")]
    pub use crate::json::Bo4eJsonExt;

    /// The `_typ` discriminant as constants, and the two markers that narrow it
    /// to the Geschäftsobjekte and the components.
    #[cfg(feature = "versioned")]
    pub use crate::{Bo4eComponent, Bo4eObject, Bo4eTyped};

    /// `rechnung.gesamtnetto.wert()` instead of `.as_ref().and_then(…)`.
    #[cfg(all(feature = "versioned", feature = "decimal"))]
    pub use crate::convenience::WertExt;

    /// Pick the price tier that applies to a quantity, honouring BO4E's gap rule.
    #[cfg(all(feature = "versioned", feature = "decimal"))]
    pub use crate::convenience::PreisstaffelSliceExt;

    /// The physical dimension behind a `Mengeneinheit` — what may be added to
    /// what, and what converts into what.
    #[cfg(feature = "versioned")]
    pub use crate::units::Dimension;

    /// Check and total a `Lastgang` or a `Zeitreihe`.
    #[cfg(all(feature = "versioned", feature = "time"))]
    pub use crate::timeseries::{Bo4eTimeSeries, IntervalReading};

    /// Read a `Lokationszuordnung` as the Lokationsbündel it describes, and check
    /// it against the structure it declares.
    #[cfg(feature = "versioned")]
    pub use crate::lokationsbuendel::{LokationsbuendelExt, LokationsbuendelObjekt};

    /// Namespaced `ZusatzAttribut` access on every BO and COM.
    ///
    /// The trait only: `Namespace` is too common a name to put in a glob import,
    /// so it is named at the one call site that needs it —
    /// `use rubo4e::zusatz_attribut::Namespace`.
    #[cfg(feature = "versioned")]
    pub use crate::zusatz_attribut::ZusatzAttributeExt;
}
