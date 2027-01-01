use super::zaehlpunkt;
use crate::error::IdentifierError;

identifier! {
    /// Messlokations-ID (MeLo-ID): 33-character string.
    ///
    /// Structure (per BDEW specification):
    /// - **Positions 1–2**: ISO 3166-1 alpha-2 country code, uppercase (e.g. `"DE"`, `"AT"`)
    /// - **Positions 3–33**: alphanumeric body `[A-Za-z0-9]` (31 characters)
    ///
    /// No checksum is applied.
    ///
    /// # Examples
    /// ```
    /// use rubo4e::identifiers::MeloId;
    ///
    /// let id = MeloId::new("DE0000000000000000000000000000001").unwrap();
    /// assert_eq!(id.as_ref(), "DE0000000000000000000000000000001");
    /// ```
    MeloId(33),
    schema = MELO_ID,
    expecting = "a 33-character Messlokations-ID",
}

impl MeloId {
    /// Reads a Messlokations-ID.
    ///
    /// # Errors
    /// - [`IdentifierError::InvalidLength`] if `s` is not 33 characters long.
    /// - [`IdentifierError::InvalidCharacter`] if the first two characters are not
    ///   `A`–`Z`, or a later one is not alphanumeric.
    pub fn new(s: &str) -> Result<Self, IdentifierError> {
        Ok(Self(zaehlpunkt::parse(s)?))
    }

    /// The ISO 3166-1 alpha-2 country code: the first two characters.
    #[must_use]
    pub fn country_code(&self) -> &str {
        &self[..2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::LengthExpectation;

    const VALID_33: &str = "DE0000000000000000000000000000001";

    #[test]
    fn valid_de_prefix_passes() {
        assert!(MeloId::new(VALID_33).is_ok());
        // Any 2-uppercase-letter country code is accepted
        assert!(MeloId::new("AB0000000000000000000000000000000").is_ok());
        // Alphanumeric body with uppercase letters is valid
        assert!(MeloId::new("DEABCDEFGHIJKLMNOPQRSTUVWXYZ12345").is_ok());
        // Mixed-case body (positions 3–33) is accepted
        assert!(MeloId::new("DEabcdefghijklmnopqrstuvwxyz12345").is_ok());
    }

    #[test]
    fn a_country_code_is_two_capital_letters() {
        for (prefix, position) in [("de", 0), ("De", 1), ("1E", 0), ("D1", 1)] {
            let id = format!("{prefix}{}", &VALID_33[2..]);
            assert!(
                matches!(
                    MeloId::new(&id),
                    Err(IdentifierError::InvalidCharacter { position: p, .. }) if p == position
                ),
                "{id}"
            );
        }
    }

    #[test]
    fn too_short_fails() {
        let short: String = "A".repeat(32);
        assert!(matches!(
            MeloId::new(&short).unwrap_err(),
            IdentifierError::InvalidLength {
                expected: LengthExpectation::Exact(33),
                actual: 32
            }
        ));
    }

    #[test]
    fn too_long_fails() {
        let long: String = "A".repeat(34);
        assert!(matches!(
            MeloId::new(&long).unwrap_err(),
            IdentifierError::InvalidLength {
                expected: LengthExpectation::Exact(33),
                actual: 34
            }
        ));
    }

    #[test]
    fn hyphen_in_value_fails() {
        let with_hyphen = "DE000000000000000000000000000000-";
        let err = MeloId::new(with_hyphen).unwrap_err();
        assert!(matches!(
            err,
            IdentifierError::InvalidCharacter {
                position: 32,
                character: '-'
            }
        ));
    }

    #[test]
    fn space_fails() {
        // 33 chars: "DE" + 29 zeros + " " + "1"
        let with_space = "DE00000000000000000000000000000 1";
        assert_eq!(with_space.len(), 33);
        let err = MeloId::new(with_space).unwrap_err();
        assert!(matches!(err, IdentifierError::InvalidCharacter { .. }));
    }

    #[test]
    fn round_trip() {
        let id = MeloId::new(VALID_33).unwrap();
        assert_eq!(id.to_string().parse::<MeloId>().unwrap(), id);
    }
}
