//! The 33-character Zählpunktbezeichnung, and the two things it can be.
//!
//! A Zählpunktbezeichnung does not always name a Messlokation. The BDEW
//! Anwendungshilfe to BK6-20-160 (§ 1.6.2) says of the e-mobility case:
//!
//! > Hinweis: Für den Zählpunkt (eMob) wird nicht die ID der Messlokation
//! > (Zählpunktbezeichnung) verwendet.
//!
//! [`MeloId`](super::MeloId) and [`Zaehlpunktbezeichnung`] therefore validate the
//! same and are different types. [`Zaehlpunkt`] adds the kind of point.
//!
//! ```
//! use rubo4e::identifiers::Zaehlpunktbezeichnung;
//! use rubo4e::identifiers::{Zaehlpunkt, Zaehlpunktart};
//!
//! let zpb = Zaehlpunktbezeichnung::new("DE0000000000000000000000000000042").unwrap();
//! let zp = Zaehlpunkt::new(Zaehlpunktart::NetzgangzeitreiheEmob, zpb);
//!
//! assert!(!zp.is_messlokation());
//! assert_eq!(zp.country_code(), "DE");
//! ```

use super::ascii::Ascii;
use crate::error::IdentifierError;

/// Validates the 33-character Zählpunktbezeichnung grammar.
///
/// Shared by [`MeloId`](super::MeloId) and [`Zaehlpunktbezeichnung`]: the two
/// carry the same grammar and differ only in what they mean, so the rule is
/// written once here rather than twice and left to drift.
///
/// - Positions 1–2: ISO 3166-1 alpha-2 country code, uppercase ASCII.
/// - Positions 3–33: `[A-Za-z0-9]`.
pub(super) fn parse(s: &str) -> Result<Ascii<33>, IdentifierError> {
    let id = Ascii::exact(s)?;
    if let Some(i) = s.bytes().take(2).position(|b| !b.is_ascii_uppercase()) {
        return Err(id.invalid_at(i));
    }
    id.require(2, |b| b.is_ascii_alphanumeric())?;
    Ok(id)
}

identifier! {
    /// A 33-character **Zählpunktbezeichnung** that is not (necessarily) a
    /// Messlokations-ID.
    ///
    /// Same grammar as [`MeloId`](super::MeloId) — 2-character ISO 3166-1 country
    /// code plus 31 alphanumerics — and deliberately a different type. MaBiS names
    /// several points with a Zählpunktbezeichnung that are not Messlokationen:
    ///
    /// | Kind | Carries |
    /// |---|---|
    /// | Zählpunkt (Netzübergabe) | the Netzgangzeitreihe between two Bilanzierungsgebiete of VNB |
    /// | Zählpunkt (eMob) | the NGZ (eMob) between the BG of the NB (VNB) and the BG of the NB (LPB) |
    /// | MaBiS-Zählpunkt für NZR (eMob) | the summed NZR (eMob) between those two BG |
    ///
    /// [`Zaehlpunktart`] enumerates them, and [`Zaehlpunkt`] pairs one with an ID.
    ///
    /// # Examples
    /// ```
    /// use rubo4e::identifiers::{MeloId, Zaehlpunktbezeichnung};
    ///
    /// let zpb = Zaehlpunktbezeichnung::new("DE0000000000000000000000000000042").unwrap();
    /// assert_eq!(zpb.country_code(), "DE");
    ///
    /// // The grammar is the same, so a MeLo-ID converts — explicitly, never by
    /// // accident, because the two are different types.
    /// let melo = MeloId::new("DE0000000000000000000000000000001").unwrap();
    /// let as_zpb = Zaehlpunktbezeichnung::from(melo);
    /// assert_eq!(as_zpb.as_ref(), melo.as_ref());
    ///
    /// // A 33-character rule, enforced the same way.
    /// assert!(Zaehlpunktbezeichnung::new("DE123").is_err());
    /// ```
    Zaehlpunktbezeichnung(33),
    schema = ZAEHLPUNKTBEZEICHNUNG,
    expecting = "a 33-character Zählpunktbezeichnung: country code and 31 alphanumeric characters",
}

impl Zaehlpunktbezeichnung {
    /// Reads a Zählpunktbezeichnung.
    ///
    /// # Errors
    /// - [`IdentifierError::InvalidLength`] if `s` is not 33 characters long.
    /// - [`IdentifierError::InvalidCharacter`] if the first two characters are not
    ///   `A`–`Z`, or a later one is not alphanumeric.
    pub fn new(s: &str) -> Result<Self, IdentifierError> {
        Ok(Self(parse(s)?))
    }

    /// The ISO 3166-1 alpha-2 country code: the first two characters.
    #[must_use]
    pub fn country_code(&self) -> &str {
        &self[..2]
    }

    /// Reads this Zählpunktbezeichnung as a Messlokations-ID.
    ///
    /// Infallible — the grammars are identical — but deliberately explicit: a
    /// Zählpunkt (eMob) is *not* a Messlokation, and the standard says so. Call
    /// this only where you know the point is one.
    #[must_use]
    pub fn into_melo_id(self) -> super::MeloId {
        super::MeloId(self.0)
    }
}

impl From<super::MeloId> for Zaehlpunktbezeichnung {
    /// Every Messlokations-ID *is* a Zählpunktbezeichnung — BO4E says so on the
    /// field itself. The reverse is [`into_melo_id`](Zaehlpunktbezeichnung::into_melo_id),
    /// which is a claim rather than a fact.
    fn from(id: super::MeloId) -> Self {
        Self(id.0)
    }
}

// ─── What a Zählpunktbezeichnung names ───────────────────────────────────────

/// Which kind of point a [`Zaehlpunktbezeichnung`] names.
///
/// It cannot be read out of the text, so it is carried beside it, for example
/// under [`well_known::ZAEHLPUNKT`](crate::zusatz_attribut::well_known::ZAEHLPUNKT).
///
/// `#[non_exhaustive]`, because MaBiS adds kinds as it adds processes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "SCREAMING_SNAKE_CASE"))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schemars",
    schemars(description = "Was ein Zählpunkt bezeichnet.")
)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
#[cfg_attr(
    feature = "utoipa",
    schema(description = "Was ein Zählpunkt bezeichnet.")
)]
#[non_exhaustive]
pub enum Zaehlpunktart {
    /// An ordinary Messlokation — the one kind BO4E models, on
    /// `Messlokation.messlokationsId`.
    Messlokation,
    /// **Zählpunkt (Netzübergabe)** — carries the Netzgangzeitreihe between two
    /// Bilanzierungsgebiete of Verteilnetzbetreiber.
    Netzuebergabe,
    /// **Zählpunkt (eMob)** — carries the NGZ (eMob) between the
    /// Bilanzierungsgebiet of the NB (VNB) and that of the NB (LPB).
    ///
    /// The one the standard warns is not a MeLo-ID.
    NetzgangzeitreiheEmob,
    /// **MaBiS-Zählpunkt für NZR (eMob)** — carries the summed Netzzeitreihe
    /// (eMob) between those same two Bilanzierungsgebiete.
    NetzzeitreiheEmob,
    /// A MaBiS-Zählpunkt that is none of the above — `LOC+Z15` on the wire.
    MabisZaehlpunkt,
}

impl Zaehlpunktart {
    /// `true` for the two kinds BK6-20-160 Modell 2 introduces.
    #[must_use]
    pub const fn is_emobilitaet(self) -> bool {
        matches!(self, Self::NetzgangzeitreiheEmob | Self::NetzzeitreiheEmob)
    }

    /// `true` if a Zählpunkt of this kind is a BO4E
    /// [`Messlokation`](crate::current::Messlokation).
    ///
    /// Only [`Messlokation`](Zaehlpunktart::Messlokation) is. This is the guard
    /// that stops a Zählpunkt (eMob) being written to `messlokationsId`.
    #[must_use]
    pub const fn is_messlokation(self) -> bool {
        matches!(self, Self::Messlokation)
    }

    /// The German label MaBiS and the BDEW Anwendungshilfe use.
    #[must_use]
    pub const fn bezeichnung(self) -> &'static str {
        match self {
            Self::Messlokation => "Messlokation",
            Self::Netzuebergabe => "Zählpunkt (Netzübergabe)",
            Self::NetzgangzeitreiheEmob => "Zählpunkt (eMob)",
            Self::NetzzeitreiheEmob => "MaBiS-Zählpunkt für NZR (eMob)",
            Self::MabisZaehlpunkt => "MaBiS-Zählpunkt",
        }
    }
}

impl std::fmt::Display for Zaehlpunktart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.bezeichnung())
    }
}

/// A Zählpunktbezeichnung together with what it names.
///
/// ```
/// use rubo4e::identifiers::{Zaehlpunkt, Zaehlpunktart, Zaehlpunktbezeichnung};
///
/// let zp = Zaehlpunkt::new(
///     Zaehlpunktart::NetzgangzeitreiheEmob,
///     Zaehlpunktbezeichnung::new("DE0000000000000000000000000000042").unwrap(),
/// );
///
/// assert!(zp.is_emobilitaet());
/// assert!(!zp.is_messlokation());
/// // …so it must not become a `Messlokation.messlokationsId`.
/// assert_eq!(zp.as_melo_id(), None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(
    feature = "schemars",
    schemars(description = "Eine Zählpunktbezeichnung und was sie bezeichnet.")
)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
#[cfg_attr(
    feature = "utoipa",
    schema(description = "Eine Zählpunktbezeichnung und was sie bezeichnet.")
)]
pub struct Zaehlpunkt {
    /// What this Zählpunkt names.
    pub art: Zaehlpunktart,
    /// The 33-character Zählpunktbezeichnung.
    pub bezeichnung: Zaehlpunktbezeichnung,
}

impl Zaehlpunkt {
    /// Pairs a Zählpunktbezeichnung with what it names.
    #[must_use]
    pub const fn new(art: Zaehlpunktart, bezeichnung: Zaehlpunktbezeichnung) -> Self {
        Self { art, bezeichnung }
    }

    /// See [`Zaehlpunktart::is_emobilitaet`].
    #[must_use]
    pub const fn is_emobilitaet(&self) -> bool {
        self.art.is_emobilitaet()
    }

    /// See [`Zaehlpunktart::is_messlokation`].
    #[must_use]
    pub const fn is_messlokation(&self) -> bool {
        self.art.is_messlokation()
    }

    /// The ID as a [`MeloId`](super::MeloId) — **only** where this
    /// Zählpunkt really is a Messlokation.
    ///
    /// `None` for every other kind: the grammars are identical, so nothing but
    /// this check stops a Zählpunkt (eMob) being filed as a Messlokation.
    #[must_use]
    pub fn as_melo_id(&self) -> Option<super::MeloId> {
        self.is_messlokation()
            .then(|| self.bezeichnung.into_melo_id())
    }

    /// The country code of the Zählpunktbezeichnung.
    #[must_use]
    pub fn country_code(&self) -> &str {
        self.bezeichnung.country_code()
    }
}

impl std::fmt::Display for Zaehlpunkt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.art, self.bezeichnung)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identifiers::MeloId;

    #[test]
    fn a_zaehlpunkt_emob_is_not_a_messlokation() {
        let zpb = Zaehlpunktbezeichnung::new("DE0000000000000000000000000000042").unwrap();
        let emob = Zaehlpunkt::new(Zaehlpunktart::NetzgangzeitreiheEmob, zpb);
        assert!(emob.is_emobilitaet());
        assert!(!emob.is_messlokation());
        assert_eq!(emob.as_melo_id(), None);

        let melo = Zaehlpunkt::new(Zaehlpunktart::Messlokation, zpb);
        assert!(!melo.is_emobilitaet());
        assert_eq!(
            melo.as_melo_id(),
            Some(MeloId::new("DE0000000000000000000000000000042").unwrap())
        );
    }

    #[test]
    fn every_zaehlpunktart_has_a_label() {
        for art in [
            Zaehlpunktart::Messlokation,
            Zaehlpunktart::Netzuebergabe,
            Zaehlpunktart::NetzgangzeitreiheEmob,
            Zaehlpunktart::NetzzeitreiheEmob,
            Zaehlpunktart::MabisZaehlpunkt,
        ] {
            assert!(!art.bezeichnung().is_empty());
            assert_eq!(art.is_messlokation(), art == Zaehlpunktart::Messlokation);
        }
    }

    #[test]
    fn accepts_the_same_grammar_as_a_melo_id() {
        let s = "DE0000000000000000000000000000042";
        assert!(Zaehlpunktbezeichnung::new(s).is_ok());
        assert!(MeloId::new(s).is_ok());
    }

    #[test]
    fn rejects_what_a_melo_id_rejects() {
        for bad in [
            "DE123",                             // too short
            "de0000000000000000000000000000042", // lower-case country code
            "DE000000000000000000000000000004-", // non-alphanumeric body
        ] {
            assert!(Zaehlpunktbezeichnung::new(bad).is_err(), "{bad}");
            assert!(MeloId::new(bad).is_err(), "{bad}");
        }
    }

    /// The conversion exists in both directions, and neither happens implicitly.
    #[test]
    fn conversions_are_explicit_in_both_directions() {
        let melo = MeloId::new("DE0000000000000000000000000000001").unwrap();
        let zpb = Zaehlpunktbezeichnung::from(melo);
        assert_eq!(zpb.as_str(), melo.as_ref());
        assert_eq!(zpb.into_melo_id(), melo);
    }

    #[test]
    fn country_helpers_read_the_prefix() {
        let zpb = Zaehlpunktbezeichnung::new("AT0000000000000000000000000000042").unwrap();
        assert_eq!(zpb.country_code(), "AT");
    }
}
