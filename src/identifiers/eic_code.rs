use super::ascii::Ascii;
use crate::error::IdentifierError;

/// The value of an EIC character: `0`–`9`, `A` = 10 … `Z` = 35, `-` = 36.
fn char_value(b: u8) -> Option<u32> {
    match b {
        b'0'..=b'9' => Some(u32::from(b - b'0')),
        b'A'..=b'Z' => Some(u32::from(b - b'A') + 10),
        b'-' => Some(36),
        _ => None,
    }
}

/// The check character for the first 15 characters, per the ENTSO-E EIC
/// implementation guide: weights 16 down to 2, then `36 - ((sum - 1) mod 37)`.
///
/// `None` if the result would be `-`, which is not allowed there.
fn check_char(base: &[u8]) -> Option<u8> {
    let sum: u32 = base
        .iter()
        .zip((2..=16).rev())
        .map(|(&b, weight)| char_value(b).unwrap_or(0) * weight)
        .sum();
    // `+ 36` is `- 1` in the same class, and cannot go below zero.
    match 36 - (sum + 36) % 37 {
        v @ 0..=9 => Some(b'0' + v as u8),
        v @ 10..=35 => Some(b'A' + (v - 10) as u8),
        _ => None,
    }
}

/// Everything but the check character: alphabet, issuing office, object type.
fn check_base(code: &Ascii<16>) -> Result<(), IdentifierError> {
    code.require(0, |b| char_value(b).is_some())?;
    let bytes = code.as_bytes();
    if let Some(i) = bytes[..2].iter().position(|&b| b == b'-') {
        return Err(code.invalid_at(i));
    }
    if EicType::from_char(char::from(bytes[2])).is_none() {
        return Err(IdentifierError::InvalidFormat {
            description: format!(
                "position 3 must be an EIC object type (A, T, V, W, X, Y or Z), got '{}'",
                char::from(bytes[2])
            )
            .into(),
        });
    }
    Ok(())
}

// ─── Object type ─────────────────────────────────────────────────────────────

/// The ENTSO-E EIC **object type**, encoded in position 3 (index 2) of the code.
///
/// The seven object types are defined by the ENTSO-E EIC Reference Manual and are
/// exhaustive: an EIC whose position-3 character is not one of them is malformed,
/// so [`EicCode`] rejects it at construction and [`EicCode::eic_type`] is total.
///
/// | Char | Variant | Meaning |
/// |------|---------|---------|
/// | `A` | [`Substation`](EicType::Substation) | Substation |
/// | `T` | [`Tieline`](EicType::Tieline) | Tie line between two areas |
/// | `V` | [`Location`](EicType::Location) | Physical location |
/// | `W` | [`ResourceObject`](EicType::ResourceObject) | Resource object (generation/consumption unit) |
/// | `X` | [`Party`](EicType::Party) | Market participant |
/// | `Y` | [`Area`](EicType::Area) | Area or domain: control areas, bidding zones |
/// | `Z` | [`MeasurementPoint`](EicType::MeasurementPoint) | Measurement point |
///
/// # German market note
///
/// A Bilanzkreis is an `X` or `Y` code, a Bilanzierungsgebiet a `Y` code; a `Y`
/// code's role is its registered EIC function. See [`BilanzkreisId`] and
/// [`BilanzierungsgebietId`].
///
/// [`BilanzkreisId`]: crate::identifiers::BilanzkreisId
/// [`BilanzierungsgebietId`]: crate::identifiers::BilanzierungsgebietId
///
/// # Examples
/// ```
/// use rubo4e::identifiers::{EicCode, EicType};
///
/// // 10YDE-EON------1 is the TenneT German control area (type Y = Area).
/// let area = EicCode::new("10YDE-EON------1").expect("valid EIC area code");
/// assert_eq!(area.eic_type(), EicType::Area);
///
/// // 11XSUEDWESTSTRO8 is a company's Bilanzkreis, a party code (type X).
/// let party = EicCode::new("11XSUEDWESTSTRO8").expect("valid EIC party code");
/// assert_eq!(party.eic_type(), EicType::Party);
/// assert_eq!(party.eic_type().as_char(), 'X');
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EicType {
    /// `A` — Substation.
    Substation,
    /// `T` — Tie line between two areas.
    Tieline,
    /// `V` — Physical location.
    Location,
    /// `W` — Resource object (generation or consumption unit).
    ResourceObject,
    /// `X` — Market participant (party).
    Party,
    /// `Y` — Area or domain: control areas, bidding zones.
    Area,
    /// `Z` — Measurement point.
    MeasurementPoint,
}

impl EicType {
    /// Every EIC object type, in ENTSO-E documentation order.
    ///
    /// This is the single source of truth for which position-3 characters
    /// [`EicCode`] accepts.
    pub const ALL: [EicType; 7] = [
        EicType::Substation,
        EicType::Tieline,
        EicType::Location,
        EicType::ResourceObject,
        EicType::Party,
        EicType::Area,
        EicType::MeasurementPoint,
    ];

    /// Returns the position-3 character for this object type.
    #[must_use]
    pub const fn as_char(self) -> char {
        match self {
            EicType::Substation => 'A',
            EicType::Tieline => 'T',
            EicType::Location => 'V',
            EicType::ResourceObject => 'W',
            EicType::Party => 'X',
            EicType::Area => 'Y',
            EicType::MeasurementPoint => 'Z',
        }
    }

    /// Parses a position-3 character into an object type.
    ///
    /// Returns `None` for any character outside `A`, `T`, `V`, `W`, `X`, `Y`, `Z`.
    ///
    /// # Examples
    /// ```
    /// use rubo4e::identifiers::EicType;
    ///
    /// assert_eq!(EicType::from_char('X'), Some(EicType::Party));
    /// assert_eq!(EicType::from_char('Y'), Some(EicType::Area));
    /// assert_eq!(EicType::from_char('B'), None);
    /// // Lowercase is not part of the EIC alphabet.
    /// assert_eq!(EicType::from_char('x'), None);
    /// ```
    #[must_use]
    pub const fn from_char(c: char) -> Option<EicType> {
        match c {
            'A' => Some(EicType::Substation),
            'T' => Some(EicType::Tieline),
            'V' => Some(EicType::Location),
            'W' => Some(EicType::ResourceObject),
            'X' => Some(EicType::Party),
            'Y' => Some(EicType::Area),
            'Z' => Some(EicType::MeasurementPoint),
            _ => None,
        }
    }

    /// Returns the ENTSO-E English name of this object type.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            EicType::Substation => "Substation",
            EicType::Tieline => "Tieline",
            EicType::Location => "Location",
            EicType::ResourceObject => "Resource Object",
            EicType::Party => "Party",
            EicType::Area => "Area or Domain",
            EicType::MeasurementPoint => "Measurement Point",
        }
    }
}

impl std::fmt::Display for EicType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.description())
    }
}

// ─── Type ────────────────────────────────────────────────────────────────────

identifier! {
    /// Energy Identification Code (EIC): 16-character code issued by ENTSO-E.
    ///
    /// Structure:
    /// - Positions 1–2:  Local Issuing Office (LIO) identifier (alphanumeric, never `-`)
    /// - Position 3:     EIC object-type character (`A`, `T`, `V`, `W`, `X`, `Y`, or `Z`)
    /// - Positions 4–15: LIO-specific code body (alphanumeric or `-` as padding)
    /// - Position 16:    Check character computed by the ENTSO-E algorithm
    ///
    /// # Object type
    ///
    /// [`EicCode::eic_type`] gives the [`EicType`] in position 3.
    ///
    /// # Examples
    /// ```
    /// use rubo4e::identifiers::{EicCode, EicType};
    ///
    /// // 10YDE-EON------1 = TenneT German control area (type Y = Area).
    /// let area = EicCode::new("10YDE-EON------1").expect("valid area EIC");
    /// assert_eq!(area.eic_type(), EicType::Area);
    /// ```
    EicCode(16),
    schema = EIC_CODE,
    expecting = "a 16-character ENTSO-E Energy Identification Code",
}

impl EicCode {
    /// Reads an EIC and verifies its check character.
    ///
    /// # Errors
    /// - [`IdentifierError::InvalidLength`] if `s` is not 16 characters long.
    /// - [`IdentifierError::InvalidCharacter`] if a character is not `[A-Z0-9-]`, or
    ///   one of the first two is `-`.
    /// - [`IdentifierError::InvalidFormat`] if position 3 is no object type.
    /// - [`IdentifierError::InvalidChecksum`] if the check character does not match.
    pub fn new(s: &str) -> Result<Self, IdentifierError> {
        let code = Ascii::exact(s)?;
        check_base(&code)?;
        let bytes = code.as_bytes();
        if check_char(&bytes[..15]) != Some(bytes[15]) {
            return Err(IdentifierError::InvalidChecksum);
        }
        Ok(Self(code))
    }

    /// Builds the code from its first 15 characters by appending the check
    /// character.
    ///
    /// ```
    /// use rubo4e::identifiers::EicCode;
    ///
    /// assert_eq!(EicCode::from_base("10YDE-EON------").unwrap(), "10YDE-EON------1");
    /// ```
    ///
    /// # Errors
    /// As [`new`](Self::new), for 15 characters.
    /// [`IdentifierError::InvalidChecksum`] means the base has no valid code: its
    /// check character would be `-`, which ENTSO-E does not allow.
    pub fn from_base(base: &str) -> Result<Self, IdentifierError> {
        let mut code = Ascii::base(base)?;
        check_base(&code)?;
        let check = check_char(code.as_bytes()).ok_or(IdentifierError::InvalidChecksum)?;
        code.push(check);
        Ok(Self(code))
    }

    /// The object type in position 3.
    #[must_use]
    pub fn eic_type(&self) -> EicType {
        self.chars()
            .nth(2)
            .and_then(EicType::from_char)
            .expect("position 3 is checked on construction")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::LengthExpectation;

    fn make_valid_eic(prefix: &str) -> String {
        EicCode::from_base(prefix)
            .unwrap_or_else(|e| panic!("{prefix}: {e}"))
            .to_string()
    }

    // ── Valid codes ───────────────────────────────────────────────────────

    #[test]
    fn constructed_code_validates() {
        // Generate valid codes from different type-char prefixes and round-trip them.
        let prefixes = [
            "10XTEST--------", // type X, padded with '-'
            "11YTEST--------", // type Y
            "10ZFOO---------", // type Z
            "11WBAR---------", // type W
            "10VBAZ---------", // type V
            "11TQUX0--------", // type T (adjusted: 11TQUX--------- would yield '-' check char)
            "10ASUB---------", // type A (Substation)
        ];
        for prefix in prefixes {
            let eic = make_valid_eic(prefix);
            assert_eq!(eic.len(), 16, "{eic} should be 16 chars");
            let code =
                EicCode::new(&eic).unwrap_or_else(|e| panic!("{eic} should be valid but: {e}"));
            // round-trip
            assert_eq!(code.to_string().parse::<EicCode>().unwrap(), code);
        }
    }

    #[test]
    fn display_equals_input() {
        let eic = make_valid_eic("10XTEST--------");
        let code = EicCode::new(&eic).unwrap();
        assert_eq!(code.to_string(), eic);
        assert_eq!(code.as_ref(), eic.as_str());
    }

    // ── Invalid codes ─────────────────────────────────────────────────────

    #[test]
    fn wrong_length_fails() {
        assert!(matches!(
            EicCode::new("10XTEST").unwrap_err(),
            IdentifierError::InvalidLength {
                expected: LengthExpectation::Exact(16),
                actual: 7
            }
        ));
    }

    #[test]
    fn too_long_fails() {
        assert!(matches!(
            EicCode::new("10XTEST-----------X").unwrap_err(),
            IdentifierError::InvalidLength {
                expected: LengthExpectation::Exact(16),
                actual: 19
            }
        ));
    }

    #[test]
    fn invalid_character_fails() {
        // '!' is not in [A-Z0-9-]
        let err = EicCode::new("10XTEST!--------").unwrap_err();
        assert!(matches!(
            err,
            IdentifierError::InvalidCharacter {
                position: 7,
                character: '!'
            }
        ));
    }

    #[test]
    fn invalid_type_char_fails() {
        // Position 3 = 'B' which is not a valid EIC type
        let invalid_type = "10BTEST---------"; // 16 chars but type='B'
                                               // Must be invalid format, not length error
        match EicCode::new(invalid_type).unwrap_err() {
            IdentifierError::InvalidFormat { .. } => {}
            other => panic!("expected InvalidFormat, got: {other}"),
        }
    }

    #[test]
    fn wrong_check_char_fails() {
        let prefix = "10XTEST--------";
        let correct = make_valid_eic(prefix);
        // Replace last char with something different
        let wrong_last = if correct.ends_with('A') { 'B' } else { 'A' };
        let wrong: String = correct[..15].to_string() + &wrong_last.to_string();
        assert!(matches!(
            EicCode::new(&wrong).unwrap_err(),
            IdentifierError::InvalidChecksum
        ));
    }

    #[test]
    fn lowercase_input_fails() {
        let err = EicCode::new("10xtest---------").unwrap_err();
        // 'x' at position 2 is invalid (lowercase not in alphabet)
        assert!(matches!(
            err,
            IdentifierError::InvalidCharacter {
                position: 2,
                character: 'x'
            }
        ));
    }

    // ── Check character ───────────────────────────────────────────────────

    /// A sum of zero has the check character `'0'`. (`000…` has no object type,
    /// so this can only be seen on the function itself.)
    #[test]
    fn a_zero_sum_prefix_has_a_check_character() {
        assert_eq!(check_char(b"000000000000000"), Some(b'0'));
    }

    /// A weighted sum of 1 (mod 37) would need `'-'`, which is not allowed as a
    /// check character, so such a prefix has no valid code.
    #[test]
    fn a_prefix_needing_a_dash_has_no_completion() {
        assert_eq!(check_char(b"000000000000087"), None);
        assert_eq!(
            EicCode::from_base("11TQUX---------").unwrap_err(),
            IdentifierError::InvalidChecksum
        );
    }

    /// The issuing office is a registered code; `-` is padding for the body.
    #[test]
    fn the_issuing_office_has_no_hyphen() {
        for (bad, position) in [("-0XTEST--------", 0), ("1-XTEST--------", 1)] {
            assert_eq!(
                EicCode::from_base(bad).unwrap_err(),
                IdentifierError::InvalidCharacter {
                    position,
                    character: '-'
                }
            );
        }
    }

    // ── Real-world public EIC codes (ENTSO-E transparency platform) ───────

    /// German TSO control area EIC codes, publicly listed on the ENTSO-E
    /// transparency platform and hardcoded in the BO4E-dotnet reference
    /// implementation (GermanControlAreas dictionary).
    #[test]
    fn real_entso_e_german_tso_codes() {
        let codes = [
            "10YDE-EON------1", // TenneT TSO GmbH & Co. KG (area Y)
            "10YDE-RWENET---I", // Amprion GmbH (area Y)
            "10YDE-VE-------2", // 50Hertz Transmission GmbH (area Y)
            "10YDE-ENBW-----N", // TransnetBW GmbH (area Y)
        ];
        for code in codes {
            assert!(
                EicCode::new(code).is_ok(),
                "Expected {code:?} to be a valid EIC code"
            );
        }
    }

    /// German bidding zone EIC code from the ENTSO-E transparency platform
    /// (DE-LU bidding zone — 10Y1001A1001A82H).
    #[test]
    fn real_entso_e_bidding_zone_code() {
        assert!(EicCode::new("10Y1001A1001A82H").is_ok());
    }

    // ── Object type (position 3) ──────────────────────────────────────────

    /// The seven ENTSO-E object types, pinned against the reference manual.
    ///
    /// `X` is the **party** type; `T`/`V` are Tieline/Location.
    #[test]
    fn eic_type_char_mapping_matches_entso_e() {
        for (c, want, desc) in [
            ('A', EicType::Substation, "Substation"),
            ('T', EicType::Tieline, "Tieline"),
            ('V', EicType::Location, "Location"),
            ('W', EicType::ResourceObject, "Resource Object"),
            ('X', EicType::Party, "Party"),
            ('Y', EicType::Area, "Area or Domain"),
            ('Z', EicType::MeasurementPoint, "Measurement Point"),
        ] {
            assert_eq!(EicType::from_char(c), Some(want), "from_char({c:?})");
            assert_eq!(want.as_char(), c, "as_char() for {want:?}");
            assert_eq!(want.description(), desc);
            assert_eq!(want.to_string(), desc);
        }
    }

    /// `ALL` must be exactly the set of characters `validate` accepts — the two
    /// are the same source of truth, so they cannot drift apart.
    #[test]
    fn eic_type_all_round_trips_and_is_exhaustive() {
        assert_eq!(EicType::ALL.len(), 7);
        for t in EicType::ALL {
            assert_eq!(EicType::from_char(t.as_char()), Some(t));
        }
        // Every other ASCII uppercase letter must be rejected.
        for c in 'A'..='Z' {
            let accepted = EicType::ALL.iter().any(|t| t.as_char() == c);
            assert_eq!(
                EicType::from_char(c).is_some(),
                accepted,
                "from_char({c:?}) disagrees with ALL"
            );
        }
    }

    /// Real published codes, classified by object type.
    ///
    /// `11X…` codes are BDEW-issued Bilanzkreise of type party.
    #[test]
    fn real_codes_classify_correctly() {
        for (code, want) in [
            ("10YDE-EON------1", EicType::Area),
            ("10YDE-RWENET---I", EicType::Area),
            ("10YDE-VE-------2", EicType::Area),
            ("10YDE-ENBW-----N", EicType::Area),
            ("10Y1001A1001A82H", EicType::Area),
            // BDEW-issued Bilanzkreise (balance groups) — party codes.
            ("11XSUEDWESTSTRO8", EicType::Party),
            ("11XENERGIE2----H", EicType::Party),
            ("11XENAGISME----J", EicType::Party),
        ] {
            let eic = EicCode::new(code).unwrap_or_else(|e| panic!("{code} should be valid: {e}"));
            assert_eq!(eic.eic_type(), want, "{code}");
        }
    }

    // ── Shared trait surface ──────────────────────────────────────────────

    /// `EicCode` must expose the same conversions as every other identifier.
    #[test]
    fn shares_the_common_identifier_trait_surface() {
        use std::borrow::Borrow;

        let eic = EicCode::new("11XSUEDWESTSTRO8").unwrap();
        // Deref<Target = str>
        assert!(eic.starts_with("11X"));
        assert_eq!(eic.len(), 16);
        // Borrow<str>
        let borrowed: &str = eic.borrow();
        assert_eq!(borrowed, "11XSUEDWESTSTRO8");
        // Into<String>
        assert_eq!(String::from(eic), "11XSUEDWESTSTRO8");
        // TryFrom<String>
        assert_eq!(EicCode::try_from("11XSUEDWESTSTRO8".to_string()), Ok(eic));
    }
}
