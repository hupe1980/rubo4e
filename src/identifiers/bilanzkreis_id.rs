//! EIC codes restricted to the object types a German market role uses.
//!
//! | Type | Object types | Role |
//! |------|--------------|------|
//! | [`BilanzkreisId`] | `X` — Party, `Y` — Area | Bilanzkreis (electricity balance group) |
//! | [`BilanzierungsgebietId`] | `Y` — Area | Bilanzierungsgebiet (balancing area) |
//!
//! Both are 16-character EIC codes with an ENTSO-E check character, issued in
//! Germany by Energie Codes und Services GmbH (ECS) for BDEW under the `11`
//! Local Issuing Office prefix.
//!
//! A `Y` code can name either role: its registered EIC function ("Balance
//! Group" or "Metering Grid Area") decides, and the code does not carry it
//! (BDEW-AWH EIC-Vergabe V1.0, §3.6.1). The two Rust types still keep one role
//! from being passed where the other is expected.

use super::eic_code::{EicCode, EicType};
use crate::error::IdentifierError;

/// Defines an EIC restricted to the object types of one market role.
macro_rules! eic_role {
    (
        $(#[$meta:meta])*
        $ty:ident,
        eic_types = [$($eic_type:expr),+ $(,)?],
        schema = $schema:ident,
        expecting = $expecting:literal,
        example = $example:literal $(,)?
    ) => {
        identifier! {
            $(#[$meta])*
            ///
            /// ```
            #[doc = concat!("use rubo4e::identifiers::{", stringify!($ty), ", EicCode};")]
            ///
            #[doc = concat!("let id = ", stringify!($ty), "::new(\"", $example, "\").unwrap();")]
            #[doc = concat!("assert!(", stringify!($ty), "::EIC_TYPES.contains(&id.eic_type()));")]
            /// let eic: EicCode = id.into();
            /// ```
            $ty(16),
            schema = $schema,
            expecting = $expecting,
        }

        impl $ty {
            /// The object types this identifier accepts in position 3.
            pub const EIC_TYPES: &'static [EicType] = &[$($eic_type),+];

            /// Reads the identifier: an EIC of one of the
            /// [`EIC_TYPES`](Self::EIC_TYPES).
            ///
            /// # Errors
            /// As [`EicCode::new`], plus [`IdentifierError::WrongEicType`] for any
            /// other object type.
            pub fn new(s: &str) -> Result<Self, IdentifierError> {
                EicCode::new(s)?.try_into()
            }

            /// Builds the identifier from its first 15 characters by appending the
            /// check character.
            ///
            /// # Errors
            /// As [`EicCode::from_base`], plus [`IdentifierError::WrongEicType`].
            pub fn from_base(base: &str) -> Result<Self, IdentifierError> {
                EicCode::from_base(base)?.try_into()
            }

            /// The object type in position 3, one of [`EIC_TYPES`](Self::EIC_TYPES).
            #[must_use]
            pub fn eic_type(&self) -> EicType {
                EicCode(self.0).eic_type()
            }
        }

        impl From<$ty> for EicCode {
            fn from(id: $ty) -> Self {
                Self(id.0)
            }
        }

        impl TryFrom<EicCode> for $ty {
            type Error = IdentifierError;
            fn try_from(eic: EicCode) -> Result<Self, Self::Error> {
                let found = eic.eic_type();
                if Self::EIC_TYPES.contains(&found) {
                    Ok(Self(eic.0))
                } else {
                    Err(IdentifierError::WrongEicType {
                        allowed: Self::EIC_TYPES,
                        found,
                    })
                }
            }
        }
    };
}

eic_role! {
    /// Bilanzkreis-ID: the EIC of an electricity balance group, object type `X` or `Y`.
    ///
    /// - `X` (Party): a company's first balance group (EIC function "Balance
    ///   Responsible Party"), and further groups registered before 01.06.2018.
    /// - `Y` (Area): further groups registered since 01.06.2018 (EIC function
    ///   "Balance Group"), valid for national business only.
    ///
    /// Source: BDEW-AWH EIC-Vergabe V1.0, §3.5.1 and §3.6.1. A `Y` value can
    /// also be a Bilanzierungsgebiet; only the EIC registry tells them apart.
    ///
    /// Gas balance groups are not EICs: the market area manager numbers them
    /// (Trading Hub Europe: `THE0BFH…`), so they stay plain text in
    /// `Bilanzierung.bilanzkreis`.
    ///
    /// Used in MaBiS (BK6-06-009) and EDIFACT `NAD`/`LOC` segments.
    BilanzkreisId,
    eic_types = [EicType::Party, EicType::Area],
    schema = BILANZKREIS_ID,
    expecting = "a 16-character EIC code with object type 'X' or 'Y' (Bilanzkreis-ID)",
    example = "11XSUEDWESTSTRO8",
}

eic_role! {
    /// Bilanzierungsgebiet-ID: the EIC of a balancing area, object type `Y`.
    ///
    /// The grid area a Marktlokation is assigned to for balancing (EIC function
    /// "Metering Grid Area"). Codes are issued by the TSO responsible for the
    /// control area, in the `11Y…` range: `11YR…` for Amprion, `11YW…` for
    /// TransnetBW.
    ///
    /// Used in MaBiS (BK6-06-009) and `StandorteigenschaftenStrom.bilanzierungsgebietEic`.
    BilanzierungsgebietId,
    eic_types = [EicType::Area],
    schema = BILANZIERUNGSGEBIET_ID,
    expecting = "a 16-character EIC code with object type 'Y' (Bilanzierungsgebiet-ID)",
    example = "11YN-0000-0001-Q",
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::IdentifierError;
    use crate::identifiers::EicCode;

    /// Real `X` Bilanzkreis codes published by German market participants.
    const REAL_X_BILANZKREISE: [&str; 3] =
        ["11XSUEDWESTSTRO8", "11XENERGIE2----H", "11XENAGISME----J"];

    /// A synthetic `Y` balance group (ECS publishes no list of them).
    const Y_BILANZKREIS: &str = "11YBK-BEISPIEL-1";

    /// Real Bilanzierungsgebiet codes from the TSOs' published VNB EIC list.
    ///
    /// Note the embedded `-` characters: ENTSO-E uses `-` as padding but does not
    /// require it to be right-aligned, so the body must not assume otherwise.
    const REAL_BILANZIERUNGSGEBIETE: [&str; 4] = [
        "11YN-0000-0001-Q",
        "11YN-0000-0002-N",
        "11YN-0000-0007-8",
        "11YN10002949-01Z",
    ];

    #[test]
    fn accepts_x_and_y_balance_groups() {
        for code in REAL_X_BILANZKREISE {
            let bk = BilanzkreisId::new(code).unwrap();
            assert_eq!(bk.as_ref(), code);
            assert_eq!(bk.eic_type(), EicType::Party);
        }
        let y = BilanzkreisId::new(Y_BILANZKREIS).unwrap();
        assert_eq!(y.eic_type(), EicType::Area);
        assert_eq!(EicCode::from(y).eic_type(), EicType::Area);
    }

    #[test]
    fn accepts_real_published_bilanzierungsgebiet_codes() {
        for code in REAL_BILANZIERUNGSGEBIETE {
            let bg = BilanzierungsgebietId::new(code).unwrap();
            assert_eq!(bg.as_ref(), code);
            assert_eq!(bg.eic_type(), EicType::Area);
        }
    }

    #[test]
    fn allowed_type_sets() {
        assert_eq!(BilanzkreisId::EIC_TYPES, &[EicType::Party, EicType::Area]);
        assert_eq!(BilanzierungsgebietId::EIC_TYPES, &[EicType::Area]);
    }

    /// The code alone cannot tell a `Y` balance group from a balancing area:
    /// both types accept a `Y` code. A balancing area never accepts `X`.
    #[test]
    fn y_codes_overlap_x_codes_do_not() {
        let bg = "11YN-0000-0001-Q";
        assert!(BilanzkreisId::new(bg).is_ok());
        assert!(BilanzierungsgebietId::new(bg).is_ok());
        assert!(BilanzierungsgebietId::new(Y_BILANZKREIS).is_ok());

        assert_eq!(
            BilanzierungsgebietId::new("11XSUEDWESTSTRO8").unwrap_err(),
            IdentifierError::WrongEicType {
                allowed: &[EicType::Area],
                found: EicType::Party,
            }
        );
    }

    #[test]
    fn rejects_other_object_types_with_a_matchable_error() {
        let z = EicCode::from_base("11ZSUEDWESTSTRO").unwrap();
        assert_eq!(z.as_ref(), "11ZSUEDWESTSTROH");
        let err = BilanzkreisId::new(z.as_ref()).unwrap_err();
        assert_eq!(
            err,
            IdentifierError::WrongEicType {
                allowed: BilanzkreisId::EIC_TYPES,
                found: EicType::MeasurementPoint,
            }
        );
        assert_eq!(
            err.to_string(),
            "wrong EIC object type: expected 'X' (Party) or 'Y' (Area or Domain), found 'Z' (Measurement Point)"
        );
    }

    #[test]
    fn rejects_invalid_length() {
        assert!(matches!(
            BilanzkreisId::new("11X-----------").unwrap_err(),
            IdentifierError::InvalidLength { .. }
        ));
        assert!(matches!(
            BilanzkreisId::from_base("11X-----------").unwrap_err(),
            IdentifierError::InvalidLength { .. }
        ));
    }

    #[test]
    fn rejects_bad_check_character() {
        for bad in ["11XSUEDWESTSTRO7", "11YBK-BEISPIEL-2"] {
            assert_eq!(
                BilanzkreisId::new(bad).unwrap_err(),
                IdentifierError::InvalidChecksum
            );
        }
    }

    #[test]
    fn from_base_computes_the_check_character() {
        assert_eq!(
            BilanzkreisId::from_base("11XSUEDWESTSTRO")
                .unwrap()
                .as_ref(),
            "11XSUEDWESTSTRO8"
        );
        assert_eq!(
            BilanzkreisId::from_base("11YBK-BEISPIEL-")
                .unwrap()
                .as_ref(),
            Y_BILANZKREIS
        );
    }

    #[test]
    fn from_base_rejects_other_object_types() {
        assert!(matches!(
            BilanzkreisId::from_base("11ZSUEDWESTSTRO").unwrap_err(),
            IdentifierError::WrongEicType { .. }
        ));
        assert!(matches!(
            BilanzierungsgebietId::from_base("11XSUEDWESTSTRO").unwrap_err(),
            IdentifierError::WrongEicType { .. }
        ));
    }

    // ── Conversions ───────────────────────────────────────────────────────

    #[test]
    fn widening_and_narrowing_round_trip() {
        for code in ["11XSUEDWESTSTRO8", Y_BILANZKREIS] {
            let bk = BilanzkreisId::new(code).unwrap();
            let eic: EicCode = bk.into();
            assert_eq!(eic.eic_type(), bk.eic_type());
            assert_eq!(BilanzkreisId::try_from(eic).unwrap(), bk);
        }
    }

    #[test]
    fn shares_the_common_identifier_trait_surface() {
        use std::borrow::Borrow;

        let bk = BilanzkreisId::new("11XSUEDWESTSTRO8").unwrap();
        assert!(bk.starts_with("11X")); // Deref<Target = str>
        let borrowed: &str = bk.borrow(); // Borrow<str>
        assert_eq!(borrowed, "11XSUEDWESTSTRO8");
        assert_eq!(String::from(bk), "11XSUEDWESTSTRO8");
        assert_eq!(bk.to_string(), bk.as_ref());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn roundtrip_serde() {
        for code in REAL_X_BILANZKREISE.into_iter().chain([Y_BILANZKREIS]) {
            let bk = BilanzkreisId::new(code).unwrap();
            let json = serde_json::to_string(&bk).unwrap();
            assert_eq!(json, format!("\"{code}\""));
            assert_eq!(serde_json::from_str::<BilanzkreisId>(&json).unwrap(), bk);
        }
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_rejects_other_object_types() {
        assert!(serde_json::from_str::<BilanzkreisId>("\"11ZSUEDWESTSTROH\"").is_err());
        assert!(serde_json::from_str::<BilanzierungsgebietId>("\"11XSUEDWESTSTRO8\"").is_err());
    }
}
