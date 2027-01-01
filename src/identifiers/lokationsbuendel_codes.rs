//! The two 13-digit BDEW codes that carry a Lokationsbündelstruktur.
//!
//! EDI@Energy's **"Codeliste der Lokationsbündelstrukturen"** (BDEW, version 1.0,
//! published 31 March 2023, to be applied from 1 October 2024) describes a
//! Netzanschluss as a *bundle*: which Marktlokationen, Messlokationen,
//! Netzlokationen and technische Ressourcen sit behind it, on which level, and in
//! which energy-flow direction. Two codes carry that:
//!
//! | Code | Says | BO4E field |
//! |---|---|---|
//! | [`Lokationsbuendelcode`] | *which* structure this bundle has | `Lokationszuordnung.lokationsbuendelcode` |
//! | [`LokationsbuendelObjektcode`] | *where in it* one object sits | `<BO>.lokationsbuendelObjektcode` |
//!
//! Both are 13-digit BDEW Codenummern ending in a §8.1 check digit, the same
//! arithmetic as a [`MaloId`](super::MaloId).
//!
//! [`crate::lokationsbuendel`] is what turns a validated code into its meaning.
//!
//! # Example
//!
//! ```
//! use rubo4e::identifiers::{Lokationsbuendelcode, LokationsbuendelObjektcode};
//!
//! // "Verbrauch mit einer Messlokation (Standard)" — the codelist prints codes
//! // with spaces for readability; the wire never has them.
//! let struktur = Lokationsbuendelcode::new("9992000000026").unwrap();
//! assert_eq!(struktur.to_grouped_string(), "9992 00000 002 6");
//!
//! // The Marktlokation (Verbrauch) on level 1 of that structure.
//! let objekt = LokationsbuendelObjektcode::new("9992000001016").unwrap();
//!
//! // A transposed digit fails the check digit.
//! assert!(Lokationsbuendelcode::new("9992000000062").is_err());
//! ```

use super::checksum::{numeric_from_base, numeric_id};
use crate::error::IdentifierError;

/// The two codes differ only in what they name, and must never be swapped.
macro_rules! lokationsbuendel_code {
    ($(#[$meta:meta])* $ty:ident, schema = $schema:ident, expecting = $expecting:literal $(,)?) => {
        identifier! {
            $(#[$meta])*
            $ty(13),
            schema = $schema,
            expecting = $expecting,
        }

        impl $ty {
            /// Reads the code and verifies its check digit.
            ///
            /// # Errors
            /// - [`IdentifierError::InvalidLength`] if `s` is not 13 characters long.
            /// - [`IdentifierError::InvalidCharacter`] if a character is not a digit.
            /// - [`IdentifierError::InvalidChecksum`] if the check digit does not match.
            pub fn new(s: &str) -> Result<Self, IdentifierError> {
                Ok(Self(numeric_id(s)?))
            }

            /// Builds the code from its first 12 digits by appending the check digit.
            ///
            /// # Errors
            /// As [`new`](Self::new), for 12 digits and without the checksum.
            pub fn from_base(base: &str) -> Result<Self, IdentifierError> {
                Ok(Self(numeric_from_base(base)?))
            }

            /// The code as the codelist prints it, for people to read:
            /// `"9992 00000 002 6"`.
            #[must_use]
            pub fn to_grouped_string(&self) -> String {
                format!("{} {} {} {}", &self[..4], &self[4..9], &self[9..12], &self[12..])
            }
        }
    };
}

lokationsbuendel_code! {
    /// Code der **Lokationsbündelstruktur** — *which* bundle structure a
    /// Netzanschluss has.
    ///
    /// Carried by `Lokationszuordnung.lokationsbuendelcode`. The codelist
    /// publishes 15 of them, from "Verbrauch ohne Messlokation (Pauschal)" to
    /// "Verbrauchskaskade mit ungemessenem Verbrauch und gemessener Erzeugung";
    /// [`Lokationsbuendelstruktur::from_code`] resolves one to its objects,
    /// their levels, directions and cardinalities.
    ///
    /// A code outside the published list still constructs, as long as its check
    /// digit is right: the codelist's own introduction says complex or special
    /// structures are agreed bilaterally rather than coded, and BDEW may extend
    /// the list. [`Lokationsbuendelstruktur::from_code`] returns `None` for one.
    ///
    /// # Examples
    /// ```
    /// use rubo4e::identifiers::Lokationsbuendelcode;
    /// use rubo4e::lokationsbuendel::Lokationsbuendelstruktur;
    ///
    /// let code = Lokationsbuendelcode::new("9992000000026").unwrap();
    /// let struktur = Lokationsbuendelstruktur::from_code(&code).unwrap();
    /// assert_eq!(struktur.bezeichnung, "Verbrauch mit einer Messlokation (Standard)");
    /// ```
    ///
    /// [`Lokationsbuendelstruktur::from_code`]: crate::lokationsbuendel::Lokationsbuendelstruktur::from_code
    Lokationsbuendelcode,
    schema = LOKATIONSBUENDEL_CODE,
    expecting = "a 13-digit Lokationsbündelstruktur code with a BDEW check digit",
}

lokationsbuendel_code! {
    /// **Objekt-Code** — *where in* a Lokationsbündelstruktur one object sits.
    ///
    /// Carried by `lokationsbuendelObjektcode` on `Marktlokation`,
    /// `Messlokation`, `Netzlokation`, `SteuerbareRessource` and
    /// `TechnischeRessource`. The code pins three facts at once: the object type
    /// (MaLo / MeLo / NeLo / TR), the energy-flow direction, and the level
    /// (1–3) — so `9992 00000 101 6` is *the* consumption Marktlokation on level 1
    /// and nothing else.
    ///
    /// [`Objektrolle::from_code`] resolves those facts.
    ///
    /// # Examples
    /// ```
    /// use rubo4e::identifiers::LokationsbuendelObjektcode;
    /// use rubo4e::lokationsbuendel::{Objektrolle, Objekttyp, Flussrichtung};
    ///
    /// let code = LokationsbuendelObjektcode::new("9992000001016").unwrap();
    /// let rolle = Objektrolle::from_code(&code).unwrap();
    /// assert_eq!(rolle.objekttyp, Objekttyp::Marktlokation);
    /// assert_eq!(rolle.richtung, Some(Flussrichtung::Verbrauch));
    /// assert_eq!(rolle.ebene, 1);
    /// ```
    ///
    /// [`Objektrolle::from_code`]: crate::lokationsbuendel::Objektrolle::from_code
    LokationsbuendelObjektcode,
    schema = LOKATIONSBUENDEL_OBJEKTCODE,
    expecting = "a 13-digit Lokationsbündel object code with a BDEW check digit",
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_structure_codes_all_verify() {
        for code in crate::lokationsbuendel::STRUKTUREN {
            assert!(
                Lokationsbuendelcode::new(code.code).is_ok(),
                "{} must satisfy the BDEW §8.1 check digit",
                code.code
            );
        }
    }

    #[test]
    fn published_object_codes_all_verify() {
        for rolle in crate::lokationsbuendel::OBJEKTROLLEN {
            assert!(
                LokationsbuendelObjektcode::new(rolle.code).is_ok(),
                "{} must satisfy the BDEW §8.1 check digit",
                rolle.code
            );
        }
    }

    #[test]
    fn grouped_matches_the_codelist_printing() {
        let c = Lokationsbuendelcode::new("9992000000026").unwrap();
        assert_eq!(c.to_grouped_string(), "9992 00000 002 6");
        let o = LokationsbuendelObjektcode::new("9992000001090").unwrap();
        assert_eq!(o.to_grouped_string(), "9992 00000 109 0");
    }

    #[test]
    fn wrong_length_and_checksum_are_rejected() {
        assert!(matches!(
            Lokationsbuendelcode::new("999200000002"),
            Err(IdentifierError::InvalidLength { .. })
        ));
        assert!(matches!(
            Lokationsbuendelcode::new("9992000000027"),
            Err(IdentifierError::InvalidChecksum)
        ));
        assert!(matches!(
            LokationsbuendelObjektcode::new("999200000101X"),
            Err(IdentifierError::InvalidCharacter { .. })
        ));
    }

    #[test]
    fn from_base_appends_the_check_digit() {
        assert_eq!(
            LokationsbuendelObjektcode::from_base("999200000101").unwrap(),
            LokationsbuendelObjektcode::new("9992000001016").unwrap()
        );
    }

    /// The two codes share an arithmetic but must not share a type: a structure
    /// code where an object code belongs describes a bundle that does not exist.
    #[test]
    fn the_two_codes_are_distinct_types() {
        let s = Lokationsbuendelcode::new("9992000000026").unwrap();
        let o = LokationsbuendelObjektcode::new("9992000000026").unwrap();
        assert_eq!(s.as_str(), o.as_str());
        // `s == o` does not compile — that is the point of the two types.
    }
}
