//! SEPA bank identifiers: [`Iban`] and [`Bic`].
//!
//! They are *not* the types of `Zahlungsinformation.iban` and `.bic`, which stay
//! `String`; see [`Zahlungsinformation::iban_checked`].
//!
//! [`Zahlungsinformation::iban_checked`]: crate::current::Zahlungsinformation::iban_checked

use super::ascii::Ascii;
use crate::error::{IdentifierError, LengthExpectation};

/// Longest IBAN that ISO 13616 allows.
const IBAN_MAX_LEN: usize = 34;

/// Shortest IBAN in the registry (Norway).
const IBAN_MIN_LEN: usize = 15;

// ─── Reading what people write ───────────────────────────────────────────────

/// Reads text written in groups and in any case, as on a bank statement.
///
/// Nothing is stored beyond `N` characters, however long the input is.
fn compact<const N: usize>(
    s: &str,
    expected: LengthExpectation,
) -> Result<Ascii<N>, IdentifierError> {
    let mut text = Ascii::EMPTY;
    for (position, character) in significant(s) {
        if !character.is_ascii_alphanumeric() {
            return Err(IdentifierError::InvalidCharacter {
                position,
                character,
            });
        }
        if !text.push(character.to_ascii_uppercase() as u8) {
            return Err(IdentifierError::InvalidLength {
                expected,
                actual: significant(s).map(|(_, c)| c.len_utf8()).sum(),
            });
        }
    }
    Ok(text)
}

fn significant(s: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    s.char_indices().filter(|(_, c)| !c.is_whitespace())
}

/// The error for the `i`-th significant character, where it stands in `s`.
fn invalid_at(s: &str, i: usize) -> IdentifierError {
    let (position, character) = significant(s)
        .nth(i)
        .unwrap_or((i, char::REPLACEMENT_CHARACTER));
    IdentifierError::InvalidCharacter {
        position,
        character,
    }
}

// ─── IBAN ────────────────────────────────────────────────────────────────────

identifier! {
    /// An International Bank Account Number (ISO 13616).
    ///
    /// Two letters of country code, two check digits, and the account number in
    /// the form of its country: for `DE`, 8 digits of Bankleitzahl and 10 of
    /// Kontonummer.
    ///
    /// # What is verified
    ///
    /// - **Structure**: length, and digits or letters in each place, as the
    ///   country registered them. A country missing from the built-in table
    ///   (registry release 101) is checked by length range and check digits only,
    ///   because the registry grows.
    /// - **Check digits**: ISO 7064 MOD 97-10, which finds every wrong digit and
    ///   every swap of two neighbouring digits.
    ///
    /// Whether the account exists cannot be seen from the number.
    ///
    /// Spaces and lowercase letters are accepted and removed.
    ///
    /// ```
    /// use rubo4e::identifiers::Iban;
    ///
    /// let iban = Iban::new("de89 3704 0044 0532 0130 00").unwrap();
    /// assert_eq!(iban, "DE89370400440532013000");
    /// assert_eq!(iban.bankleitzahl(), Some("37040044"));
    /// assert_eq!(iban.to_grouped_string(), "DE89 3704 0044 0532 0130 00");
    ///
    /// assert!(Iban::new("DE89370400440532013090").is_err()); // two digits swapped
    /// ```
    Iban(34),
    schema = IBAN,
    expecting = "an IBAN with valid check digits",
}

/// The account-number structure of each country, from the IBAN registry, release
/// 101: runs of `n` digits, `a` letters, `c` either. Sorted by country.
static BBAN_STRUCTURES: &[(&str, &str)] = &[
    ("AD", "8n12c"),
    ("AE", "19n"),
    ("AL", "8n16c"),
    ("AT", "16n"),
    ("AZ", "4a20c"),
    ("BA", "16n"),
    ("BE", "12n"),
    ("BG", "4a6n8c"),
    ("BH", "4a14c"),
    ("BI", "23n"),
    ("BR", "23n1a1c"),
    ("BY", "4c4n16c"),
    ("CH", "5n12c"),
    ("CR", "18n"),
    ("CY", "8n16c"),
    ("CZ", "20n"),
    ("DE", "18n"),
    ("DJ", "23n"),
    ("DK", "14n"),
    ("DO", "4c20n"),
    ("EE", "16n"),
    ("EG", "25n"),
    ("ES", "20n"),
    ("FI", "14n"),
    ("FK", "2a12n"),
    ("FO", "14n"),
    ("FR", "10n11c2n"),
    ("GB", "4a14n"),
    ("GE", "2a16n"),
    ("GI", "4a15c"),
    ("GL", "14n"),
    ("GR", "7n16c"),
    ("GT", "24c"),
    ("HN", "4a20n"),
    ("HR", "17n"),
    ("HU", "24n"),
    ("IE", "4a14n"),
    ("IL", "19n"),
    ("IQ", "4a15n"),
    ("IS", "22n"),
    ("IT", "1a10n12c"),
    ("JO", "4a4n18c"),
    ("KW", "4a22c"),
    ("KZ", "3n13c"),
    ("LB", "4n20c"),
    ("LC", "4a24c"),
    ("LI", "5n12c"),
    ("LT", "16n"),
    ("LU", "3n13c"),
    ("LV", "4a13c"),
    ("LY", "21n"),
    ("MC", "10n11c2n"),
    ("MD", "20c"),
    ("ME", "18n"),
    ("MK", "3n10c2n"),
    ("MN", "16n"),
    ("MR", "23n"),
    ("MT", "4a5n18c"),
    ("MU", "4a19n3a"),
    ("NI", "4a20n"),
    ("NL", "4a10n"),
    ("NO", "11n"),
    ("OM", "3n16c"),
    ("PK", "4a16c"),
    ("PL", "24n"),
    ("PS", "4a21c"),
    ("PT", "21n"),
    ("QA", "4a21c"),
    ("RO", "4a16c"),
    ("RS", "18n"),
    ("RU", "14n15c"),
    ("SA", "2n18c"),
    ("SC", "4a20n3a"),
    ("SD", "14n"),
    ("SE", "20n"),
    ("SI", "15n"),
    ("SK", "20n"),
    ("SM", "1a10n12c"),
    ("SO", "19n"),
    ("ST", "21n"),
    ("SV", "4a20n"),
    ("TL", "19n"),
    ("TN", "20n"),
    ("TR", "6n16c"),
    ("UA", "6n19c"),
    ("VA", "18n"),
    ("VG", "4a16n"),
    ("XK", "16n"),
    ("YE", "4a4n18c"),
];

fn bban_structure(country: &str) -> Option<&'static str> {
    BBAN_STRUCTURES
        .binary_search_by_key(&country, |&(c, _)| c)
        .ok()
        .map(|i| BBAN_STRUCTURES[i].1)
}

/// Splits `"4a14n"` into `(4, b'a')` and `(14, b'n')`.
fn groups(structure: &str) -> impl Iterator<Item = (usize, u8)> + '_ {
    structure
        .split_inclusive(|c: char| c.is_ascii_lowercase())
        .filter_map(|g| {
            let (n, class) = g.split_at(g.len() - 1);
            Some((n.parse().ok()?, class.as_bytes()[0]))
        })
}

/// ISO 7064 MOD 97-10 with the first four characters moved to the end; a valid
/// IBAN leaves 1. Letters count as 10 to 35.
fn mod97_is_one(iban: &[u8]) -> bool {
    let (head, bban) = iban.split_at(4);
    let remainder = bban.iter().chain(head).fold(0u32, |r, &b| {
        if b.is_ascii_digit() {
            (r * 10 + u32::from(b - b'0')) % 97
        } else {
            (r * 100 + u32::from(b - b'A') + 10) % 97
        }
    });
    remainder == 1
}

impl Iban {
    /// Reads an IBAN, ignoring spaces and case.
    ///
    /// # Errors
    /// - [`IdentifierError::InvalidCharacter`] if a character does not fit the
    ///   structure, at its position in `s`.
    /// - [`IdentifierError::InvalidLength`] if the length is not the one of the
    ///   country, counted without spaces.
    /// - [`IdentifierError::InvalidChecksum`] if the check digits do not match.
    pub fn new(s: &str) -> Result<Self, IdentifierError> {
        let any_length = LengthExpectation::RangeInclusive {
            min: IBAN_MIN_LEN,
            max: IBAN_MAX_LEN,
        };
        let iban: Ascii<34> = compact(s, any_length.clone())?;
        let bytes = iban.as_bytes();
        let wrong_length = |expected| IdentifierError::InvalidLength {
            expected,
            actual: bytes.len(),
        };
        if bytes.len() < IBAN_MIN_LEN {
            return Err(wrong_length(any_length));
        }
        check_group(s, bytes, 0, 2, b'a')?;
        check_group(s, bytes, 2, 2, b'n')?;

        if let Some(structure) = bban_structure(&iban.as_str()[..2]) {
            let len = 4 + groups(structure).map(|(n, _)| n).sum::<usize>();
            if bytes.len() != len {
                return Err(wrong_length(LengthExpectation::Exact(len)));
            }
            let mut start = 4;
            for (n, class) in groups(structure) {
                check_group(s, bytes, start, n, class)?;
                start += n;
            }
        }

        // The procedure only produces 02 to 98.
        let impossible = matches!(&bytes[2..4], b"00" | b"01" | b"99");
        if impossible || !mod97_is_one(bytes) {
            return Err(IdentifierError::InvalidChecksum);
        }
        Ok(Self(iban))
    }

    /// The ISO 3166-1 alpha-2 country code.
    #[must_use]
    pub fn country_code(&self) -> &str {
        &self[..2]
    }

    /// The two check digits.
    #[must_use]
    pub fn check_digits(&self) -> &str {
        &self[2..4]
    }

    /// The account number in the form of its country: everything after the check
    /// digits.
    #[must_use]
    pub fn bban(&self) -> &str {
        &self[4..]
    }

    /// The Bankleitzahl of a German IBAN; `None` for any other country.
    #[must_use]
    pub fn bankleitzahl(&self) -> Option<&str> {
        self.starts_with("DE").then(|| &self[4..12])
    }

    /// The Kontonummer of a German IBAN; `None` for any other country.
    #[must_use]
    pub fn kontonummer(&self) -> Option<&str> {
        self.starts_with("DE").then(|| &self[12..])
    }

    /// The IBAN in groups of four, for people to read.
    #[must_use]
    pub fn to_grouped_string(&self) -> String {
        let mut out = String::with_capacity(self.len() + self.len() / 4);
        for (i, c) in self.chars().enumerate() {
            if i > 0 && i % 4 == 0 {
                out.push(' ');
            }
            out.push(c);
        }
        out
    }
}

/// Requires `n` characters of `class` from `start` on: `n` digits, `a` letters,
/// `c` either. `bytes` are the significant characters of `s`.
fn check_group(
    s: &str,
    bytes: &[u8],
    start: usize,
    n: usize,
    class: u8,
) -> Result<(), IdentifierError> {
    let ok = |b: &u8| match class {
        b'n' => b.is_ascii_digit(),
        b'a' => b.is_ascii_uppercase(),
        _ => true,
    };
    match bytes[start..start + n].iter().position(|b| !ok(b)) {
        Some(i) => Err(invalid_at(s, start + i)),
        None => Ok(()),
    }
}

// ─── BIC ─────────────────────────────────────────────────────────────────────

identifier! {
    /// A Business Identifier Code (ISO 9362), also called SWIFT code.
    ///
    /// 4 letters or digits of party prefix, 2 letters of country code, 2 letters or
    /// digits of party suffix, and optionally 3 of branch. ISO 9362 defines no
    /// check digit, so only this form is verified.
    ///
    /// Spaces and lowercase letters are accepted and removed.
    ///
    /// ```
    /// use rubo4e::identifiers::Bic;
    ///
    /// let bic = Bic::new("COBADEFFXXX").unwrap();
    /// assert_eq!(bic.country_code(), "DE");
    /// assert_eq!(bic.branch_code(), Some("XXX"));
    /// assert!(bic.is_head_office());
    ///
    /// assert!(Bic::new("MARKDEFF").unwrap().is_head_office());
    /// assert!(Bic::new("COBADEFFX").is_err());
    /// ```
    Bic(11),
    schema = BIC,
    expecting = "a BIC of 8 or 11 characters",
}

impl Bic {
    /// Reads a BIC, ignoring spaces and case.
    ///
    /// # Errors
    /// - [`IdentifierError::InvalidLength`] if it is not 8 or 11 characters long,
    ///   counted without spaces.
    /// - [`IdentifierError::InvalidCharacter`] if the country code is not two
    ///   letters, or another character is not alphanumeric.
    pub fn new(s: &str) -> Result<Self, IdentifierError> {
        let expected = LengthExpectation::OneOf(&[8, 11]);
        let bic: Ascii<11> = compact(s, expected.clone())?;
        let bytes = bic.as_bytes();
        if !matches!(bytes.len(), 8 | 11) {
            return Err(IdentifierError::InvalidLength {
                expected,
                actual: bytes.len(),
            });
        }
        check_group(s, bytes, 4, 2, b'a')?;
        Ok(Self(bic))
    }

    /// The first 4 characters, which name the institution.
    #[must_use]
    pub fn party_prefix(&self) -> &str {
        &self[..4]
    }

    /// The ISO 3166-1 alpha-2 country code.
    #[must_use]
    pub fn country_code(&self) -> &str {
        &self[4..6]
    }

    /// Characters 7 and 8, formerly called location code.
    #[must_use]
    pub fn party_suffix(&self) -> &str {
        &self[6..8]
    }

    /// The 3-character branch code; `None` for the 8-character form.
    #[must_use]
    pub fn branch_code(&self) -> Option<&str> {
        self.get(8..).filter(|b| !b.is_empty())
    }

    /// `true` for the 8-character form and for branch `XXX`.
    #[must_use]
    pub fn is_head_office(&self) -> bool {
        matches!(self.branch_code(), None | Some("XXX"))
    }

    /// `true` if the party is not connected to the SWIFT network: its suffix ends
    /// in `1`.
    #[must_use]
    pub fn is_passive(&self) -> bool {
        self.party_suffix().ends_with('1')
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── IBAN ─────────────────────────────────────────────────────────────────

    /// Published test IBANs from the ECBS / national registries. Every one of
    /// these is a documented example, not a value invented here.
    #[test]
    fn accepts_published_test_ibans() {
        for iban in [
            "DE89370400440532013000",          // ECBS, Germany
            "GB82WEST12345698765432",          // ECBS, United Kingdom
            "FR1420041010050500013M02606",     // France
            "AT611904300234573201",            // Austria
            "CH9300762011623852957",           // Switzerland
            "NL91ABNA0417164300",              // Netherlands
            "BE68539007547034",                // Belgium
            "IT60X0542811101000000123456",     // Italy
            "ES9121000418450200051332",        // Spain
            "NO9386011117947",                 // Norway — the shortest registered format
            "MT84MALT011000012345MTLCAST001S", // Malta — 31 characters
        ] {
            assert!(Iban::new(iban).is_ok(), "{iban} is a published valid IBAN");
        }
    }

    /// The check exists to catch exactly these two kinds of typo.
    #[test]
    fn rejects_the_errors_mod97_is_designed_to_catch() {
        let valid = "DE89370400440532013000";
        assert!(Iban::new(valid).is_ok());

        // Every single-digit substitution in the BBAN must fail.
        for pos in 4..valid.len() {
            let mut bytes = valid.as_bytes().to_vec();
            let orig = bytes[pos];
            bytes[pos] = if orig == b'9' { b'8' } else { orig + 1 };
            let mutated = String::from_utf8(bytes).expect("ascii");
            assert!(
                Iban::new(&mutated).is_err(),
                "a single-digit error at {pos} slipped through: {mutated}"
            );
        }

        // …as must every transposition of two adjacent, differing characters.
        for pos in 4..valid.len() - 1 {
            let mut bytes = valid.as_bytes().to_vec();
            if bytes[pos] == bytes[pos + 1] {
                continue;
            }
            bytes.swap(pos, pos + 1);
            let mutated = String::from_utf8(bytes).expect("ascii");
            assert!(
                Iban::new(&mutated).is_err(),
                "a transposition at {pos} slipped through: {mutated}"
            );
        }
    }

    #[test]
    fn normalises_grouping_and_case() {
        let canonical = Iban::new("DE89370400440532013000").unwrap();
        for written in [
            "DE89 3704 0044 0532 0130 00",
            "de89370400440532013000",
            "  DE89 3704 0044 0532 0130 00  ",
            "DE89\t3704\n0044 0532 0130 00",
        ] {
            assert_eq!(Iban::new(written).unwrap(), canonical, "{written:?}");
        }
        // …and the stored form is always compact.
        assert_eq!(canonical.as_ref(), "DE89370400440532013000");
        assert_eq!(canonical.to_string(), "DE89370400440532013000");
    }

    #[test]
    fn renders_the_print_form_in_groups_of_four() {
        let iban = Iban::new("DE89370400440532013000").unwrap();
        assert_eq!(iban.to_grouped_string(), "DE89 3704 0044 0532 0130 00");
        // The print form parses back to the same value.
        assert_eq!(Iban::new(&iban.to_grouped_string()).unwrap(), iban);
    }

    #[test]
    fn splits_a_german_iban_into_its_parts() {
        let iban = Iban::new("DE89370400440532013000").unwrap();
        assert_eq!(iban.country_code(), "DE");
        assert_eq!(iban.check_digits(), "89");
        assert_eq!(iban.bban(), "370400440532013000");
        assert_eq!(iban.bankleitzahl(), Some("37040044"));
        assert_eq!(iban.kontonummer(), Some("0532013000"));
    }

    #[test]
    fn a_country_specific_length_is_enforced() {
        // A German IBAN is 22 characters; 21 has the wrong length even before
        // the checksum gets a say.
        let err = Iban::new("DE8937040044053201300").unwrap_err();
        assert_eq!(
            err,
            IdentifierError::InvalidLength {
                expected: LengthExpectation::Exact(22),
                actual: 21,
            }
        );
    }

    /// An unregistered country code must not be rejected on length alone — the
    /// registry grows, and this table will lag it.
    #[test]
    fn an_unregistered_country_is_left_to_the_checksum() {
        assert_eq!(bban_structure("ZZ"), None);
        // A well-formed "ZZ" IBAN with correct check digits is accepted…
        let candidate = with_correct_check_digits("ZZ", "12345678901234");
        assert!(
            Iban::new(&candidate).is_ok(),
            "{candidate} has valid check digits and an unknown country"
        );
        // …but a wrong checksum still fails.
        let mut bad = candidate.into_bytes();
        bad[2] = if bad[2] == b'0' { b'1' } else { b'0' };
        assert!(Iban::new(&String::from_utf8(bad).unwrap()).is_err());
    }

    /// The lookup is a binary search, which needs a sorted table.
    #[test]
    fn the_structure_table_is_sorted_and_well_formed() {
        assert!(BBAN_STRUCTURES.windows(2).all(|w| w[0].0 < w[1].0));
        for &(country, structure) in BBAN_STRUCTURES {
            let len = 4 + groups(structure).map(|(n, _)| n).sum::<usize>();
            assert!((IBAN_MIN_LEN..=IBAN_MAX_LEN).contains(&len), "{country}");
            assert!(groups(structure).all(|(_, class)| b"nac".contains(&class)));
        }
        assert_eq!(bban_structure("DE"), Some("18n"));
    }

    /// Correct check digits do not help if the account number has letters where
    /// the country only uses digits.
    #[test]
    fn the_structure_of_the_country_is_enforced() {
        let iban = with_correct_check_digits("DE", "ABCDEFGH0532013000");
        assert_eq!(
            Iban::new(&iban).unwrap_err(),
            IdentifierError::InvalidCharacter {
                position: 4,
                character: 'A'
            }
        );
        // Norway: 11 digits, no letters. Malta: 4 letters, 5 digits, 18 of either.
        assert!(Iban::new(&with_correct_check_digits("NO", "8601111794X")).is_err());
        assert!(Iban::new(&with_correct_check_digits(
            "MT",
            "MALT011000012345MTLCAST001S"
        ))
        .is_ok());
        assert!(Iban::new(&with_correct_check_digits(
            "MT",
            "MAL1011000012345MTLCAST001S"
        ))
        .is_err());
    }

    /// 00, 01 and 99 satisfy the arithmetic for some accounts, but the procedure
    /// only ever produces 02 to 98.
    #[test]
    fn impossible_check_digits_are_refused() {
        let mut tried = 0;
        for account in 0..300 {
            for check in ["00", "01", "99"] {
                let iban = format!("DE{check}{account:018}");
                if mod97_is_one(iban.as_bytes()) {
                    tried += 1;
                    assert_eq!(Iban::new(&iban), Err(IdentifierError::InvalidChecksum));
                }
            }
        }
        assert!(tried > 0);
    }

    #[test]
    fn error_positions_are_those_of_the_input() {
        let input = "DE89 3704 0044 0532 0130 0x";
        assert_eq!(
            Iban::new(input).unwrap_err(),
            IdentifierError::InvalidCharacter {
                position: 26,
                character: 'x'
            }
        );
        let input = "COBA 1EFF";
        assert_eq!(
            Bic::new(input).unwrap_err(),
            IdentifierError::InvalidCharacter {
                position: 5,
                character: '1'
            }
        );
    }

    #[test]
    fn overlong_input_is_refused() {
        let long = "D".repeat(1_000_000);
        assert!(matches!(
            Iban::new(&long),
            Err(IdentifierError::InvalidLength {
                actual: 1_000_000,
                ..
            })
        ));
    }

    /// Builds a syntactically valid IBAN for `country` + `bban` by computing the
    /// check digits the ISO 7064 way, so the test does not hard-code one.
    fn with_correct_check_digits(country: &str, bban: &str) -> String {
        for candidate in 2..=98u32 {
            let iban = format!("{country}{candidate:02}{bban}");
            if mod97_is_one(iban.as_bytes()) {
                return iban;
            }
        }
        unreachable!("some two-digit checksum always satisfies MOD-97")
    }

    #[test]
    fn rejects_malformed_shapes() {
        for (bad, why) in [
            ("", "empty"),
            ("DE89", "far too short"),
            ("D189370400440532013000", "digit in the country code"),
            ("DEX9370400440532013000", "letter in the check digits"),
            ("DE89370400440532013-00", "punctuation in the BBAN"),
            ("DE8937040044053201300012345678", "too long for DE"),
            (
                "DE89370400440532013000DE89370400440532013000",
                "past the ISO ceiling",
            ),
        ] {
            assert!(Iban::new(bad).is_err(), "{bad:?} must be rejected ({why})");
        }
    }

    /// Non-ASCII input must be rejected without panicking on a byte index that
    /// falls inside a multi-byte character.
    #[test]
    fn rejects_non_ascii_without_panicking() {
        for bad in [
            "DE89370400440532013ÄÖÜ",
            "DEß9370400440532013000",
            "🏦🏦🏦🏦🏦🏦🏦🏦🏦🏦🏦🏦🏦🏦🏦",
        ] {
            assert!(Iban::new(bad).is_err(), "{bad:?}");
        }
    }

    // ── BIC ──────────────────────────────────────────────────────────────────

    #[test]
    fn accepts_real_german_bics() {
        for bic in [
            "COBADEFFXXX", // Commerzbank
            "MARKDEFF",    // Bundesbank, 8-character form
            "DEUTDEFF",    // Deutsche Bank
            "GENODEF1S04", // a cooperative bank, alphanumeric branch
            "PBNKDEFFXXX",
            "E1NEDEFF", // ISO 9362 allows digits in the party prefix
        ] {
            assert!(Bic::new(bic).is_ok(), "{bic} is a real BIC");
        }
    }

    #[test]
    fn splits_a_bic_into_its_parts() {
        let bic = Bic::new("GENODEF1S04").unwrap();
        assert_eq!(bic.party_prefix(), "GENO");
        assert_eq!(bic.country_code(), "DE");
        assert_eq!(bic.party_suffix(), "F1");
        assert_eq!(bic.branch_code(), Some("S04"));
        assert!(!bic.is_head_office());
        assert!(bic.is_passive(), "suffix ending in 1");
    }

    #[test]
    fn head_office_is_either_form() {
        assert!(Bic::new("MARKDEFF").unwrap().is_head_office());
        assert!(Bic::new("COBADEFFXXX").unwrap().is_head_office());
        assert!(!Bic::new("COBADEFF100").unwrap().is_head_office());
    }

    #[test]
    fn rejects_malformed_bics() {
        for (bad, why) in [
            ("", "empty"),
            ("COBADEF", "7 characters"),
            ("COBADEFFX", "9 characters"),
            ("COBADEFFXX", "10 characters"),
            ("COBADEFFXXXX", "12 characters"),
            ("C-BADEFFXXX", "punctuation in the party prefix"),
            ("COBAD1FFXXX", "digit in the country code"),
            ("COBA-EFFXXX", "punctuation"),
        ] {
            assert!(Bic::new(bad).is_err(), "{bad:?} must be rejected ({why})");
        }
    }

    #[test]
    fn normalises_bic_case_and_spacing() {
        assert_eq!(
            Bic::new("coba deff xxx").unwrap(),
            Bic::new("COBADEFFXXX").unwrap()
        );
    }
}
