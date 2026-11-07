#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Auflistung sämtlicher existierender Komponenten.
#[non_exhaustive]
pub enum ComTyp {
    #[cfg_attr(feature = "serde", serde(rename = "ADRESSE"))]
    Adresse,
    #[cfg_attr(feature = "serde", serde(rename = "ANGEBOTSPOSITION"))]
    Angebotsposition,
    #[cfg_attr(feature = "serde", serde(rename = "ANGEBOTSTEIL"))]
    Angebotsteil,
    #[cfg_attr(feature = "serde", serde(rename = "ANGEBOTSVARIANTE"))]
    Angebotsvariante,
    #[cfg_attr(feature = "serde", serde(rename = "AUFABSCHLAG"))]
    AufAbschlag,
    #[cfg_attr(feature = "serde", serde(rename = "AUSSCHREIBUNGSDETAIL"))]
    Ausschreibungsdetail,
    #[cfg_attr(feature = "serde", serde(rename = "AUSSCHREIBUNGSLOS"))]
    Ausschreibungslos,
    #[cfg_attr(feature = "serde", serde(rename = "BETRAG"))]
    Betrag,
    #[cfg_attr(feature = "serde", serde(rename = "DIENSTLEISTUNG"))]
    Dienstleistung,
    #[cfg_attr(feature = "serde", serde(rename = "EINHEITSPREISPOSITION"))]
    EinheitsPreisposition,
    #[cfg_attr(feature = "serde", serde(rename = "ENERGIEHERKUNFT"))]
    Energieherkunft,
    #[cfg_attr(feature = "serde", serde(rename = "ENERGIEMIX"))]
    Energiemix,
    #[cfg_attr(feature = "serde", serde(rename = "FREMDKOSTENBLOCK"))]
    Fremdkostenblock,
    #[cfg_attr(feature = "serde", serde(rename = "FREMDKOSTENPOSITION"))]
    Fremdkostenposition,
    #[cfg_attr(feature = "serde", serde(rename = "GEOKOORDINATEN"))]
    Geokoordinaten,
    #[cfg_attr(feature = "serde", serde(rename = "KATASTERADRESSE"))]
    Katasteradresse,
    #[cfg_attr(feature = "serde", serde(rename = "KONFIGURATIONSPRODUKT"))]
    Konfigurationsprodukt,
    #[cfg_attr(feature = "serde", serde(rename = "KONTAKTWEG"))]
    Kontaktweg,
    #[cfg_attr(feature = "serde", serde(rename = "KONZESSIONSABGABE"))]
    Konzessionsabgabe,
    #[cfg_attr(feature = "serde", serde(rename = "KOSTENBLOCK"))]
    Kostenblock,
    #[cfg_attr(feature = "serde", serde(rename = "KOSTENPOSITION"))]
    Kostenposition,
    #[cfg_attr(feature = "serde", serde(rename = "LASTPROFIL"))]
    Lastprofil,
    #[cfg_attr(feature = "serde", serde(rename = "LASTVARIABLEPREISPOSITION"))]
    LastvariablePreisposition,
    #[cfg_attr(feature = "serde", serde(rename = "MARKTGEBIETINFO"))]
    MarktgebietInfo,
    #[cfg_attr(feature = "serde", serde(rename = "MENGE"))]
    Menge,
    #[cfg_attr(feature = "serde", serde(rename = "MESSWERT"))]
    Messwert,
    #[cfg_attr(feature = "serde", serde(rename = "PREIS"))]
    Preis,
    #[cfg_attr(feature = "serde", serde(rename = "PREISGARANTIE"))]
    Preisgarantie,
    #[cfg_attr(feature = "serde", serde(rename = "PREISPOSITION"))]
    Preisposition,
    #[cfg_attr(feature = "serde", serde(rename = "PREISSTAFFEL"))]
    Preisstaffel,
    #[cfg_attr(feature = "serde", serde(rename = "RECHNUNGSPOSITION"))]
    Rechnungsposition,
    #[cfg_attr(feature = "serde", serde(rename = "REGIONSOPERATION"))]
    Regionsoperation,
    #[cfg_attr(feature = "serde", serde(rename = "REGIONSPREIS"))]
    Regionspreis,
    #[cfg_attr(feature = "serde", serde(rename = "REGIONSZEITSCHEIBE"))]
    Regionszeitscheibe,
    #[cfg_attr(feature = "serde", serde(rename = "RELATIVEPREISPOSITION"))]
    RelativePreisposition,
    #[cfg_attr(feature = "serde", serde(rename = "SIGMOIDPARAMETER"))]
    Sigmoidparameter,
    #[cfg_attr(feature = "serde", serde(rename = "STANDORTEIGENSCHAFTENGAS"))]
    StandorteigenschaftenGas,
    #[cfg_attr(feature = "serde", serde(rename = "STANDORTEIGENSCHAFTENSTROM"))]
    StandorteigenschaftenStrom,
    #[cfg_attr(feature = "serde", serde(rename = "STEUERBETRAG"))]
    Steuerbetrag,
    #[cfg_attr(feature = "serde", serde(rename = "TAGESPARAMETER"))]
    Tagesparameter,
    #[cfg_attr(feature = "serde", serde(rename = "TARIFBERECHNUNGSPARAMETER"))]
    Tarifberechnungsparameter,
    #[cfg_attr(feature = "serde", serde(rename = "TARIFEINSCHRAENKUNG"))]
    Tarifeinschraenkung,
    #[cfg_attr(feature = "serde", serde(rename = "TARIFPREIS"))]
    Tarifpreis,
    #[cfg_attr(feature = "serde", serde(rename = "TARIFPREISPOSITION"))]
    Tarifpreisposition,
    #[cfg_attr(feature = "serde", serde(rename = "TARIFPREISZEITSCHEIBE"))]
    Tarifpreiszeitscheibe,
    #[cfg_attr(feature = "serde", serde(rename = "UMSCHALTZEIT"))]
    Umschaltzeit,
    #[cfg_attr(feature = "serde", serde(rename = "UNTERSCHRIFT"))]
    Unterschrift,
    #[cfg_attr(feature = "serde", serde(rename = "VERTRAGSKONDITIONEN"))]
    Vertragskonditionen,
    #[cfg_attr(feature = "serde", serde(rename = "VERTRAGSTEIL"))]
    Vertragsteil,
    #[cfg_attr(feature = "serde", serde(rename = "VERWENDUNGSZWECKPROMARKTROLLE"))]
    VerwendungszweckProMarktrolle,
    #[cfg_attr(feature = "serde", serde(rename = "VORAUSZAHLUNG"))]
    Vorauszahlung,
    #[cfg_attr(feature = "serde", serde(rename = "ZAEHLWERK"))]
    Zaehlwerk,
    #[cfg_attr(feature = "serde", serde(rename = "ZAEHLZEITREGISTER"))]
    Zaehlzeitregister,
    #[cfg_attr(feature = "serde", serde(rename = "ZAEHLZEITSAISON"))]
    Zaehlzeitsaison,
    #[cfg_attr(feature = "serde", serde(rename = "ZAEHLZEITTAGTYP"))]
    Zaehlzeittagtyp,
    #[cfg_attr(feature = "serde", serde(rename = "ZAHLUNGSINFORMATION"))]
    Zahlungsinformation,
    #[cfg_attr(feature = "serde", serde(rename = "ZEITRAUM"))]
    Zeitraum,
    #[cfg_attr(feature = "serde", serde(rename = "ZEITREIHENWERT"))]
    Zeitreihenwert,
    #[cfg_attr(feature = "serde", serde(rename = "ZEITVARIABLEPREISPOSITION"))]
    ZeitvariablePreisposition,
    #[cfg_attr(feature = "serde", serde(rename = "ZUSTAENDIGKEIT"))]
    Zustaendigkeit,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl ComTyp {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`ComTyp::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Adresse,
        Self::Angebotsposition,
        Self::Angebotsteil,
        Self::Angebotsvariante,
        Self::AufAbschlag,
        Self::Ausschreibungsdetail,
        Self::Ausschreibungslos,
        Self::Betrag,
        Self::Dienstleistung,
        Self::EinheitsPreisposition,
        Self::Energieherkunft,
        Self::Energiemix,
        Self::Fremdkostenblock,
        Self::Fremdkostenposition,
        Self::Geokoordinaten,
        Self::Katasteradresse,
        Self::Konfigurationsprodukt,
        Self::Kontaktweg,
        Self::Konzessionsabgabe,
        Self::Kostenblock,
        Self::Kostenposition,
        Self::Lastprofil,
        Self::LastvariablePreisposition,
        Self::MarktgebietInfo,
        Self::Menge,
        Self::Messwert,
        Self::Preis,
        Self::Preisgarantie,
        Self::Preisposition,
        Self::Preisstaffel,
        Self::Rechnungsposition,
        Self::Regionsoperation,
        Self::Regionspreis,
        Self::Regionszeitscheibe,
        Self::RelativePreisposition,
        Self::Sigmoidparameter,
        Self::StandorteigenschaftenGas,
        Self::StandorteigenschaftenStrom,
        Self::Steuerbetrag,
        Self::Tagesparameter,
        Self::Tarifberechnungsparameter,
        Self::Tarifeinschraenkung,
        Self::Tarifpreis,
        Self::Tarifpreisposition,
        Self::Tarifpreiszeitscheibe,
        Self::Umschaltzeit,
        Self::Unterschrift,
        Self::Vertragskonditionen,
        Self::Vertragsteil,
        Self::VerwendungszweckProMarktrolle,
        Self::Vorauszahlung,
        Self::Zaehlwerk,
        Self::Zaehlzeitregister,
        Self::Zaehlzeitsaison,
        Self::Zaehlzeittagtyp,
        Self::Zahlungsinformation,
        Self::Zeitraum,
        Self::Zeitreihenwert,
        Self::ZeitvariablePreisposition,
        Self::Zustaendigkeit,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`ComTyp::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `ComTyp`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`ComTyp::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::ComTyp;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(ComTyp::iter_known().count(), ComTyp::COUNT);
    /// assert!(ComTyp::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`ComTyp::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Adresse => "ADRESSE",
            Self::Angebotsposition => "ANGEBOTSPOSITION",
            Self::Angebotsteil => "ANGEBOTSTEIL",
            Self::Angebotsvariante => "ANGEBOTSVARIANTE",
            Self::AufAbschlag => "AUFABSCHLAG",
            Self::Ausschreibungsdetail => "AUSSCHREIBUNGSDETAIL",
            Self::Ausschreibungslos => "AUSSCHREIBUNGSLOS",
            Self::Betrag => "BETRAG",
            Self::Dienstleistung => "DIENSTLEISTUNG",
            Self::EinheitsPreisposition => "EINHEITSPREISPOSITION",
            Self::Energieherkunft => "ENERGIEHERKUNFT",
            Self::Energiemix => "ENERGIEMIX",
            Self::Fremdkostenblock => "FREMDKOSTENBLOCK",
            Self::Fremdkostenposition => "FREMDKOSTENPOSITION",
            Self::Geokoordinaten => "GEOKOORDINATEN",
            Self::Katasteradresse => "KATASTERADRESSE",
            Self::Konfigurationsprodukt => "KONFIGURATIONSPRODUKT",
            Self::Kontaktweg => "KONTAKTWEG",
            Self::Konzessionsabgabe => "KONZESSIONSABGABE",
            Self::Kostenblock => "KOSTENBLOCK",
            Self::Kostenposition => "KOSTENPOSITION",
            Self::Lastprofil => "LASTPROFIL",
            Self::LastvariablePreisposition => "LASTVARIABLEPREISPOSITION",
            Self::MarktgebietInfo => "MARKTGEBIETINFO",
            Self::Menge => "MENGE",
            Self::Messwert => "MESSWERT",
            Self::Preis => "PREIS",
            Self::Preisgarantie => "PREISGARANTIE",
            Self::Preisposition => "PREISPOSITION",
            Self::Preisstaffel => "PREISSTAFFEL",
            Self::Rechnungsposition => "RECHNUNGSPOSITION",
            Self::Regionsoperation => "REGIONSOPERATION",
            Self::Regionspreis => "REGIONSPREIS",
            Self::Regionszeitscheibe => "REGIONSZEITSCHEIBE",
            Self::RelativePreisposition => "RELATIVEPREISPOSITION",
            Self::Sigmoidparameter => "SIGMOIDPARAMETER",
            Self::StandorteigenschaftenGas => "STANDORTEIGENSCHAFTENGAS",
            Self::StandorteigenschaftenStrom => "STANDORTEIGENSCHAFTENSTROM",
            Self::Steuerbetrag => "STEUERBETRAG",
            Self::Tagesparameter => "TAGESPARAMETER",
            Self::Tarifberechnungsparameter => "TARIFBERECHNUNGSPARAMETER",
            Self::Tarifeinschraenkung => "TARIFEINSCHRAENKUNG",
            Self::Tarifpreis => "TARIFPREIS",
            Self::Tarifpreisposition => "TARIFPREISPOSITION",
            Self::Tarifpreiszeitscheibe => "TARIFPREISZEITSCHEIBE",
            Self::Umschaltzeit => "UMSCHALTZEIT",
            Self::Unterschrift => "UNTERSCHRIFT",
            Self::Vertragskonditionen => "VERTRAGSKONDITIONEN",
            Self::Vertragsteil => "VERTRAGSTEIL",
            Self::VerwendungszweckProMarktrolle => "VERWENDUNGSZWECKPROMARKTROLLE",
            Self::Vorauszahlung => "VORAUSZAHLUNG",
            Self::Zaehlwerk => "ZAEHLWERK",
            Self::Zaehlzeitregister => "ZAEHLZEITREGISTER",
            Self::Zaehlzeitsaison => "ZAEHLZEITSAISON",
            Self::Zaehlzeittagtyp => "ZAEHLZEITTAGTYP",
            Self::Zahlungsinformation => "ZAHLUNGSINFORMATION",
            Self::Zeitraum => "ZEITRAUM",
            Self::Zeitreihenwert => "ZEITREIHENWERT",
            Self::ZeitvariablePreisposition => "ZEITVARIABLEPREISPOSITION",
            Self::Zustaendigkeit => "ZUSTAENDIGKEIT",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`ComTyp::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::ComTyp;
    /// assert_eq!(ComTyp::from_wire("ADRESSE"), Ok(ComTyp::Adresse));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(ComTyp::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(ComTyp::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "ADRESSE" => Ok(Self::Adresse),
            "ANGEBOTSPOSITION" => Ok(Self::Angebotsposition),
            "ANGEBOTSTEIL" => Ok(Self::Angebotsteil),
            "ANGEBOTSVARIANTE" => Ok(Self::Angebotsvariante),
            "AUFABSCHLAG" => Ok(Self::AufAbschlag),
            "AUSSCHREIBUNGSDETAIL" => Ok(Self::Ausschreibungsdetail),
            "AUSSCHREIBUNGSLOS" => Ok(Self::Ausschreibungslos),
            "BETRAG" => Ok(Self::Betrag),
            "DIENSTLEISTUNG" => Ok(Self::Dienstleistung),
            "EINHEITSPREISPOSITION" => Ok(Self::EinheitsPreisposition),
            "ENERGIEHERKUNFT" => Ok(Self::Energieherkunft),
            "ENERGIEMIX" => Ok(Self::Energiemix),
            "FREMDKOSTENBLOCK" => Ok(Self::Fremdkostenblock),
            "FREMDKOSTENPOSITION" => Ok(Self::Fremdkostenposition),
            "GEOKOORDINATEN" => Ok(Self::Geokoordinaten),
            "KATASTERADRESSE" => Ok(Self::Katasteradresse),
            "KONFIGURATIONSPRODUKT" => Ok(Self::Konfigurationsprodukt),
            "KONTAKTWEG" => Ok(Self::Kontaktweg),
            "KONZESSIONSABGABE" => Ok(Self::Konzessionsabgabe),
            "KOSTENBLOCK" => Ok(Self::Kostenblock),
            "KOSTENPOSITION" => Ok(Self::Kostenposition),
            "LASTPROFIL" => Ok(Self::Lastprofil),
            "LASTVARIABLEPREISPOSITION" => Ok(Self::LastvariablePreisposition),
            "MARKTGEBIETINFO" => Ok(Self::MarktgebietInfo),
            "MENGE" => Ok(Self::Menge),
            "MESSWERT" => Ok(Self::Messwert),
            "PREIS" => Ok(Self::Preis),
            "PREISGARANTIE" => Ok(Self::Preisgarantie),
            "PREISPOSITION" => Ok(Self::Preisposition),
            "PREISSTAFFEL" => Ok(Self::Preisstaffel),
            "RECHNUNGSPOSITION" => Ok(Self::Rechnungsposition),
            "REGIONSOPERATION" => Ok(Self::Regionsoperation),
            "REGIONSPREIS" => Ok(Self::Regionspreis),
            "REGIONSZEITSCHEIBE" => Ok(Self::Regionszeitscheibe),
            "RELATIVEPREISPOSITION" => Ok(Self::RelativePreisposition),
            "SIGMOIDPARAMETER" => Ok(Self::Sigmoidparameter),
            "STANDORTEIGENSCHAFTENGAS" => Ok(Self::StandorteigenschaftenGas),
            "STANDORTEIGENSCHAFTENSTROM" => Ok(Self::StandorteigenschaftenStrom),
            "STEUERBETRAG" => Ok(Self::Steuerbetrag),
            "TAGESPARAMETER" => Ok(Self::Tagesparameter),
            "TARIFBERECHNUNGSPARAMETER" => Ok(Self::Tarifberechnungsparameter),
            "TARIFEINSCHRAENKUNG" => Ok(Self::Tarifeinschraenkung),
            "TARIFPREIS" => Ok(Self::Tarifpreis),
            "TARIFPREISPOSITION" => Ok(Self::Tarifpreisposition),
            "TARIFPREISZEITSCHEIBE" => Ok(Self::Tarifpreiszeitscheibe),
            "UMSCHALTZEIT" => Ok(Self::Umschaltzeit),
            "UNTERSCHRIFT" => Ok(Self::Unterschrift),
            "VERTRAGSKONDITIONEN" => Ok(Self::Vertragskonditionen),
            "VERTRAGSTEIL" => Ok(Self::Vertragsteil),
            "VERWENDUNGSZWECKPROMARKTROLLE" => Ok(Self::VerwendungszweckProMarktrolle),
            "VORAUSZAHLUNG" => Ok(Self::Vorauszahlung),
            "ZAEHLWERK" => Ok(Self::Zaehlwerk),
            "ZAEHLZEITREGISTER" => Ok(Self::Zaehlzeitregister),
            "ZAEHLZEITSAISON" => Ok(Self::Zaehlzeitsaison),
            "ZAEHLZEITTAGTYP" => Ok(Self::Zaehlzeittagtyp),
            "ZAHLUNGSINFORMATION" => Ok(Self::Zahlungsinformation),
            "ZEITRAUM" => Ok(Self::Zeitraum),
            "ZEITREIHENWERT" => Ok(Self::Zeitreihenwert),
            "ZEITVARIABLEPREISPOSITION" => Ok(Self::ZeitvariablePreisposition),
            "ZUSTAENDIGKEIT" => Ok(Self::Zustaendigkeit),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`ComTyp::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for ComTyp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for ComTyp {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`ComTyp::from_wire`].
impl std::str::FromStr for ComTyp {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for ComTyp {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for ComTyp {
    const VARIANTS: &'static [Self] = Self::VARIANTS;
    const COUNT: usize = Self::COUNT;
    fn as_wire(&self) -> &'static str {
        Self::as_wire(self)
    }
    fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        Self::from_wire(s)
    }
    fn is_unknown(&self) -> bool {
        Self::is_unknown(self)
    }
}
#[cfg(feature = "versioned")]
impl crate::Bo4eStrict for ComTyp {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for ComTyp {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
