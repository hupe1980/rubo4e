#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Auflistung sämtlicher existierender Geschäftsobjekte.
#[non_exhaustive]
pub enum BoTyp {
    #[cfg_attr(feature = "serde", serde(rename = "ANGEBOT"))]
    Angebot,
    #[cfg_attr(feature = "serde", serde(rename = "AUSSCHREIBUNG"))]
    Ausschreibung,
    #[cfg_attr(feature = "serde", serde(rename = "BILANZIERUNG"))]
    Bilanzierung,
    #[cfg_attr(feature = "serde", serde(rename = "BUENDELVERTRAG"))]
    Buendelvertrag,
    #[cfg_attr(feature = "serde", serde(rename = "ENERGIEMENGE"))]
    Energiemenge,
    #[cfg_attr(feature = "serde", serde(rename = "FREMDKOSTEN"))]
    Fremdkosten,
    #[cfg_attr(feature = "serde", serde(rename = "GERAET"))]
    Geraet,
    #[cfg_attr(feature = "serde", serde(rename = "GESCHAEFTSOBJEKT"))]
    Geschaeftsobjekt,
    #[cfg_attr(feature = "serde", serde(rename = "GESCHAEFTSPARTNER"))]
    Geschaeftspartner,
    #[cfg_attr(feature = "serde", serde(rename = "KOSTEN"))]
    Kosten,
    #[cfg_attr(feature = "serde", serde(rename = "LASTGANG"))]
    Lastgang,
    #[cfg_attr(feature = "serde", serde(rename = "MARKTLOKATION"))]
    Marktlokation,
    #[cfg_attr(feature = "serde", serde(rename = "MESSLOKATION"))]
    Messlokation,
    #[cfg_attr(feature = "serde", serde(rename = "NETZLOKATION"))]
    Netzlokation,
    #[cfg_attr(feature = "serde", serde(rename = "MARKTTEILNEHMER"))]
    Marktteilnehmer,
    #[cfg_attr(feature = "serde", serde(rename = "NETZNUTZUNGSRECHNUNG"))]
    Netznutzungsrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "TECHNISCHERESSOURCE"))]
    TechnischeRessource,
    #[cfg_attr(feature = "serde", serde(rename = "STEUERBARERESSOURCE"))]
    SteuerbareRessource,
    #[cfg_attr(feature = "serde", serde(rename = "PERSON"))]
    Person,
    #[cfg_attr(feature = "serde", serde(rename = "PREISBLATT"))]
    Preisblatt,
    #[cfg_attr(feature = "serde", serde(rename = "PREISBLATTDIENSTLEISTUNG"))]
    PreisblattDienstleistung,
    #[cfg_attr(feature = "serde", serde(rename = "PREISBLATTHARDWARE"))]
    PreisblattHardware,
    #[cfg_attr(feature = "serde", serde(rename = "PREISBLATTKONZESSIONSABGABE"))]
    PreisblattKonzessionsabgabe,
    #[cfg_attr(feature = "serde", serde(rename = "PREISBLATTMESSUNG"))]
    PreisblattMessung,
    #[cfg_attr(feature = "serde", serde(rename = "PREISBLATTNETZNUTZUNG"))]
    PreisblattNetznutzung,
    #[cfg_attr(feature = "serde", serde(rename = "PREISBLATTUMLAGEN"))]
    Preisblattumlagen,
    #[cfg_attr(feature = "serde", serde(rename = "RECHNUNG"))]
    Rechnung,
    #[cfg_attr(feature = "serde", serde(rename = "REGION"))]
    Region,
    #[cfg_attr(feature = "serde", serde(rename = "STANDORTEIGENSCHAFTEN"))]
    Standorteigenschaften,
    #[cfg_attr(feature = "serde", serde(rename = "TARIF"))]
    Tarif,
    #[cfg_attr(feature = "serde", serde(rename = "TARIFINFO"))]
    Tarifinfo,
    #[cfg_attr(feature = "serde", serde(rename = "TARIFKOSTEN"))]
    Tarifkosten,
    #[cfg_attr(feature = "serde", serde(rename = "TARIFPREISBLATT"))]
    Tarifpreisblatt,
    #[cfg_attr(feature = "serde", serde(rename = "VERTRAG"))]
    Vertrag,
    #[cfg_attr(feature = "serde", serde(rename = "ZAEHLER"))]
    Zaehler,
    #[cfg_attr(feature = "serde", serde(rename = "ZAEHLZEITDEFINITION"))]
    Zaehlzeitdefinition,
    #[cfg_attr(feature = "serde", serde(rename = "ZEITREIHE"))]
    Zeitreihe,
    #[cfg_attr(feature = "serde", serde(rename = "LOKATIONSZUORDNUNG"))]
    Lokationszuordnung,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl BoTyp {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`BoTyp::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Angebot,
        Self::Ausschreibung,
        Self::Bilanzierung,
        Self::Buendelvertrag,
        Self::Energiemenge,
        Self::Fremdkosten,
        Self::Geraet,
        Self::Geschaeftsobjekt,
        Self::Geschaeftspartner,
        Self::Kosten,
        Self::Lastgang,
        Self::Marktlokation,
        Self::Messlokation,
        Self::Netzlokation,
        Self::Marktteilnehmer,
        Self::Netznutzungsrechnung,
        Self::TechnischeRessource,
        Self::SteuerbareRessource,
        Self::Person,
        Self::Preisblatt,
        Self::PreisblattDienstleistung,
        Self::PreisblattHardware,
        Self::PreisblattKonzessionsabgabe,
        Self::PreisblattMessung,
        Self::PreisblattNetznutzung,
        Self::Preisblattumlagen,
        Self::Rechnung,
        Self::Region,
        Self::Standorteigenschaften,
        Self::Tarif,
        Self::Tarifinfo,
        Self::Tarifkosten,
        Self::Tarifpreisblatt,
        Self::Vertrag,
        Self::Zaehler,
        Self::Zaehlzeitdefinition,
        Self::Zeitreihe,
        Self::Lokationszuordnung,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`BoTyp::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `BoTyp`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`BoTyp::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::BoTyp;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(BoTyp::iter_known().count(), BoTyp::COUNT);
    /// assert!(BoTyp::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`BoTyp::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Angebot => "ANGEBOT",
            Self::Ausschreibung => "AUSSCHREIBUNG",
            Self::Bilanzierung => "BILANZIERUNG",
            Self::Buendelvertrag => "BUENDELVERTRAG",
            Self::Energiemenge => "ENERGIEMENGE",
            Self::Fremdkosten => "FREMDKOSTEN",
            Self::Geraet => "GERAET",
            Self::Geschaeftsobjekt => "GESCHAEFTSOBJEKT",
            Self::Geschaeftspartner => "GESCHAEFTSPARTNER",
            Self::Kosten => "KOSTEN",
            Self::Lastgang => "LASTGANG",
            Self::Marktlokation => "MARKTLOKATION",
            Self::Messlokation => "MESSLOKATION",
            Self::Netzlokation => "NETZLOKATION",
            Self::Marktteilnehmer => "MARKTTEILNEHMER",
            Self::Netznutzungsrechnung => "NETZNUTZUNGSRECHNUNG",
            Self::TechnischeRessource => "TECHNISCHERESSOURCE",
            Self::SteuerbareRessource => "STEUERBARERESSOURCE",
            Self::Person => "PERSON",
            Self::Preisblatt => "PREISBLATT",
            Self::PreisblattDienstleistung => "PREISBLATTDIENSTLEISTUNG",
            Self::PreisblattHardware => "PREISBLATTHARDWARE",
            Self::PreisblattKonzessionsabgabe => "PREISBLATTKONZESSIONSABGABE",
            Self::PreisblattMessung => "PREISBLATTMESSUNG",
            Self::PreisblattNetznutzung => "PREISBLATTNETZNUTZUNG",
            Self::Preisblattumlagen => "PREISBLATTUMLAGEN",
            Self::Rechnung => "RECHNUNG",
            Self::Region => "REGION",
            Self::Standorteigenschaften => "STANDORTEIGENSCHAFTEN",
            Self::Tarif => "TARIF",
            Self::Tarifinfo => "TARIFINFO",
            Self::Tarifkosten => "TARIFKOSTEN",
            Self::Tarifpreisblatt => "TARIFPREISBLATT",
            Self::Vertrag => "VERTRAG",
            Self::Zaehler => "ZAEHLER",
            Self::Zaehlzeitdefinition => "ZAEHLZEITDEFINITION",
            Self::Zeitreihe => "ZEITREIHE",
            Self::Lokationszuordnung => "LOKATIONSZUORDNUNG",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`BoTyp::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::BoTyp;
    /// assert_eq!(BoTyp::from_wire("ANGEBOT"), Ok(BoTyp::Angebot));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(BoTyp::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(BoTyp::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "ANGEBOT" => Ok(Self::Angebot),
            "AUSSCHREIBUNG" => Ok(Self::Ausschreibung),
            "BILANZIERUNG" => Ok(Self::Bilanzierung),
            "BUENDELVERTRAG" => Ok(Self::Buendelvertrag),
            "ENERGIEMENGE" => Ok(Self::Energiemenge),
            "FREMDKOSTEN" => Ok(Self::Fremdkosten),
            "GERAET" => Ok(Self::Geraet),
            "GESCHAEFTSOBJEKT" => Ok(Self::Geschaeftsobjekt),
            "GESCHAEFTSPARTNER" => Ok(Self::Geschaeftspartner),
            "KOSTEN" => Ok(Self::Kosten),
            "LASTGANG" => Ok(Self::Lastgang),
            "MARKTLOKATION" => Ok(Self::Marktlokation),
            "MESSLOKATION" => Ok(Self::Messlokation),
            "NETZLOKATION" => Ok(Self::Netzlokation),
            "MARKTTEILNEHMER" => Ok(Self::Marktteilnehmer),
            "NETZNUTZUNGSRECHNUNG" => Ok(Self::Netznutzungsrechnung),
            "TECHNISCHERESSOURCE" => Ok(Self::TechnischeRessource),
            "STEUERBARERESSOURCE" => Ok(Self::SteuerbareRessource),
            "PERSON" => Ok(Self::Person),
            "PREISBLATT" => Ok(Self::Preisblatt),
            "PREISBLATTDIENSTLEISTUNG" => Ok(Self::PreisblattDienstleistung),
            "PREISBLATTHARDWARE" => Ok(Self::PreisblattHardware),
            "PREISBLATTKONZESSIONSABGABE" => Ok(Self::PreisblattKonzessionsabgabe),
            "PREISBLATTMESSUNG" => Ok(Self::PreisblattMessung),
            "PREISBLATTNETZNUTZUNG" => Ok(Self::PreisblattNetznutzung),
            "PREISBLATTUMLAGEN" => Ok(Self::Preisblattumlagen),
            "RECHNUNG" => Ok(Self::Rechnung),
            "REGION" => Ok(Self::Region),
            "STANDORTEIGENSCHAFTEN" => Ok(Self::Standorteigenschaften),
            "TARIF" => Ok(Self::Tarif),
            "TARIFINFO" => Ok(Self::Tarifinfo),
            "TARIFKOSTEN" => Ok(Self::Tarifkosten),
            "TARIFPREISBLATT" => Ok(Self::Tarifpreisblatt),
            "VERTRAG" => Ok(Self::Vertrag),
            "ZAEHLER" => Ok(Self::Zaehler),
            "ZAEHLZEITDEFINITION" => Ok(Self::Zaehlzeitdefinition),
            "ZEITREIHE" => Ok(Self::Zeitreihe),
            "LOKATIONSZUORDNUNG" => Ok(Self::Lokationszuordnung),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`BoTyp::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for BoTyp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for BoTyp {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`BoTyp::from_wire`].
impl std::str::FromStr for BoTyp {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for BoTyp {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for BoTyp {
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
impl crate::Bo4eStrict for BoTyp {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for BoTyp {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
