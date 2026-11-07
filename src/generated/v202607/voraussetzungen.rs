#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Voraussetzungen, die erfüllt sein müssen, damit dieser Tarif zur Anwendung kommen kann.
#[non_exhaustive]
pub enum Voraussetzungen {
    #[cfg_attr(feature = "serde", serde(rename = "EINZUGSERMAECHTIGUNG"))]
    Einzugsermaechtigung,
    #[cfg_attr(feature = "serde", serde(rename = "ZEITPUNKT"))]
    Zeitpunkt,
    #[cfg_attr(feature = "serde", serde(rename = "LIEFERANBINDUNG_EINE"))]
    LieferanbindungEine,
    #[cfg_attr(feature = "serde", serde(rename = "LIEFERANBINDUNG_ALLE"))]
    LieferanbindungAlle,
    #[cfg_attr(feature = "serde", serde(rename = "GEWERBE"))]
    Gewerbe,
    #[cfg_attr(feature = "serde", serde(rename = "LASTPROFIL"))]
    Lastprofil,
    #[cfg_attr(feature = "serde", serde(rename = "ZAEHLERTYP_GROESSE"))]
    ZaehlertypGroesse,
    #[cfg_attr(feature = "serde", serde(rename = "AUSSCHLUSS_GROSSVERBRAUCHER"))]
    AusschlussGrossverbraucher,
    #[cfg_attr(feature = "serde", serde(rename = "NEUKUNDE"))]
    Neukunde,
    #[cfg_attr(feature = "serde", serde(rename = "BESTIMMTE_VERTRAGSFORMALITAETEN"))]
    BestimmteVertragsformalitaeten,
    #[cfg_attr(feature = "serde", serde(rename = "SELBSTABLESUNG"))]
    Selbstablesung,
    #[cfg_attr(feature = "serde", serde(rename = "ONLINEVORAUSSETZUNG"))]
    Onlinevoraussetzung,
    #[cfg_attr(feature = "serde", serde(rename = "MINDESTUMSATZ"))]
    Mindestumsatz,
    #[cfg_attr(feature = "serde", serde(rename = "ZUSATZPRODUKT"))]
    Zusatzprodukt,
    #[cfg_attr(feature = "serde", serde(rename = "NEUKUNDE_MIT_VORAUSSETZUNGEN"))]
    NeukundeMitVoraussetzungen,
    #[cfg_attr(feature = "serde", serde(rename = "DIREKTVERTRIEB"))]
    Direktvertrieb,
    #[cfg_attr(feature = "serde", serde(rename = "ANSCHLUSSART"))]
    Anschlussart,
    #[cfg_attr(feature = "serde", serde(rename = "ANSCHLUSSWERT"))]
    Anschlusswert,
    #[cfg_attr(feature = "serde", serde(rename = "ALTER_KUNDENANLAGE"))]
    AlterKundenanlage,
    #[cfg_attr(feature = "serde", serde(rename = "ANLAGEBESCHAFFENHEIT"))]
    Anlagebeschaffenheit,
    #[cfg_attr(feature = "serde", serde(rename = "BETRIEBSSTUNDENBEGRENZUNG"))]
    Betriebsstundenbegrenzung,
    #[cfg_attr(feature = "serde", serde(rename = "FREIGABEZEITEN"))]
    Freigabezeiten,
    #[cfg_attr(feature = "serde", serde(rename = "FAMILIENSTRUKTUR"))]
    Familienstruktur,
    #[cfg_attr(feature = "serde", serde(rename = "MITGLIEDSCHAFT"))]
    Mitgliedschaft,
    #[cfg_attr(feature = "serde", serde(rename = "STAATLICHE_FOERDERUNG"))]
    StaatlicheFoerderung,
    #[cfg_attr(feature = "serde", serde(rename = "BESONDERE_VERBRAUCHSSTELLE"))]
    BesondereVerbrauchsstelle,
    #[cfg_attr(feature = "serde", serde(rename = "NIEDRIGENERGIE"))]
    Niedrigenergie,
    #[cfg_attr(feature = "serde", serde(rename = "ORTSTEILE_LIEFERGEBIET"))]
    OrtsteileLiefergebiet,
    #[cfg_attr(feature = "serde", serde(rename = "WAERMEBEDARF_ERDGAS"))]
    WaermebedarfErdgas,
    #[cfg_attr(feature = "serde", serde(rename = "MAX_ZAEHLER_LIEFERSTELLEN"))]
    MaxZaehlerLieferstellen,
    #[cfg_attr(feature = "serde", serde(rename = "LIEFERUNGSBESCHRAENKUNG_GASART"))]
    LieferungsbeschraenkungGasart,
    #[cfg_attr(feature = "serde", serde(rename = "KOMBI_BONI"))]
    KombiBoni,
    #[cfg_attr(feature = "serde", serde(rename = "ALTVERTRAG"))]
    Altvertrag,
    #[cfg_attr(feature = "serde", serde(rename = "VORGESCHRIEBENE_ZUSATZANLAGE"))]
    VorgeschriebeneZusatzanlage,
    #[cfg_attr(feature = "serde", serde(rename = "MEHRERE_ZAEHLER_ABNAHMESTELLEN"))]
    MehrereZaehlerAbnahmestellen,
    #[cfg_attr(feature = "serde", serde(rename = "BESTIMMTER_ABNAHMEFALL"))]
    BestimmterAbnahmefall,
    #[cfg_attr(feature = "serde", serde(rename = "ZUSATZMODALITAET"))]
    Zusatzmodalitaet,
    #[cfg_attr(feature = "serde", serde(rename = "NACHWEIS_ZAHLUNGSFAEHIGKEIT"))]
    NachweisZahlungsfaehigkeit,
    #[cfg_attr(feature = "serde", serde(rename = "UMSTELLUNG_ENERGIEART"))]
    UmstellungEnergieart,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Voraussetzungen {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Voraussetzungen::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Einzugsermaechtigung,
        Self::Zeitpunkt,
        Self::LieferanbindungEine,
        Self::LieferanbindungAlle,
        Self::Gewerbe,
        Self::Lastprofil,
        Self::ZaehlertypGroesse,
        Self::AusschlussGrossverbraucher,
        Self::Neukunde,
        Self::BestimmteVertragsformalitaeten,
        Self::Selbstablesung,
        Self::Onlinevoraussetzung,
        Self::Mindestumsatz,
        Self::Zusatzprodukt,
        Self::NeukundeMitVoraussetzungen,
        Self::Direktvertrieb,
        Self::Anschlussart,
        Self::Anschlusswert,
        Self::AlterKundenanlage,
        Self::Anlagebeschaffenheit,
        Self::Betriebsstundenbegrenzung,
        Self::Freigabezeiten,
        Self::Familienstruktur,
        Self::Mitgliedschaft,
        Self::StaatlicheFoerderung,
        Self::BesondereVerbrauchsstelle,
        Self::Niedrigenergie,
        Self::OrtsteileLiefergebiet,
        Self::WaermebedarfErdgas,
        Self::MaxZaehlerLieferstellen,
        Self::LieferungsbeschraenkungGasart,
        Self::KombiBoni,
        Self::Altvertrag,
        Self::VorgeschriebeneZusatzanlage,
        Self::MehrereZaehlerAbnahmestellen,
        Self::BestimmterAbnahmefall,
        Self::Zusatzmodalitaet,
        Self::NachweisZahlungsfaehigkeit,
        Self::UmstellungEnergieart,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Voraussetzungen::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Voraussetzungen`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Voraussetzungen::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Voraussetzungen;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Voraussetzungen::iter_known().count(), Voraussetzungen::COUNT);
    /// assert!(Voraussetzungen::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Voraussetzungen::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Einzugsermaechtigung => "EINZUGSERMAECHTIGUNG",
            Self::Zeitpunkt => "ZEITPUNKT",
            Self::LieferanbindungEine => "LIEFERANBINDUNG_EINE",
            Self::LieferanbindungAlle => "LIEFERANBINDUNG_ALLE",
            Self::Gewerbe => "GEWERBE",
            Self::Lastprofil => "LASTPROFIL",
            Self::ZaehlertypGroesse => "ZAEHLERTYP_GROESSE",
            Self::AusschlussGrossverbraucher => "AUSSCHLUSS_GROSSVERBRAUCHER",
            Self::Neukunde => "NEUKUNDE",
            Self::BestimmteVertragsformalitaeten => "BESTIMMTE_VERTRAGSFORMALITAETEN",
            Self::Selbstablesung => "SELBSTABLESUNG",
            Self::Onlinevoraussetzung => "ONLINEVORAUSSETZUNG",
            Self::Mindestumsatz => "MINDESTUMSATZ",
            Self::Zusatzprodukt => "ZUSATZPRODUKT",
            Self::NeukundeMitVoraussetzungen => "NEUKUNDE_MIT_VORAUSSETZUNGEN",
            Self::Direktvertrieb => "DIREKTVERTRIEB",
            Self::Anschlussart => "ANSCHLUSSART",
            Self::Anschlusswert => "ANSCHLUSSWERT",
            Self::AlterKundenanlage => "ALTER_KUNDENANLAGE",
            Self::Anlagebeschaffenheit => "ANLAGEBESCHAFFENHEIT",
            Self::Betriebsstundenbegrenzung => "BETRIEBSSTUNDENBEGRENZUNG",
            Self::Freigabezeiten => "FREIGABEZEITEN",
            Self::Familienstruktur => "FAMILIENSTRUKTUR",
            Self::Mitgliedschaft => "MITGLIEDSCHAFT",
            Self::StaatlicheFoerderung => "STAATLICHE_FOERDERUNG",
            Self::BesondereVerbrauchsstelle => "BESONDERE_VERBRAUCHSSTELLE",
            Self::Niedrigenergie => "NIEDRIGENERGIE",
            Self::OrtsteileLiefergebiet => "ORTSTEILE_LIEFERGEBIET",
            Self::WaermebedarfErdgas => "WAERMEBEDARF_ERDGAS",
            Self::MaxZaehlerLieferstellen => "MAX_ZAEHLER_LIEFERSTELLEN",
            Self::LieferungsbeschraenkungGasart => "LIEFERUNGSBESCHRAENKUNG_GASART",
            Self::KombiBoni => "KOMBI_BONI",
            Self::Altvertrag => "ALTVERTRAG",
            Self::VorgeschriebeneZusatzanlage => "VORGESCHRIEBENE_ZUSATZANLAGE",
            Self::MehrereZaehlerAbnahmestellen => "MEHRERE_ZAEHLER_ABNAHMESTELLEN",
            Self::BestimmterAbnahmefall => "BESTIMMTER_ABNAHMEFALL",
            Self::Zusatzmodalitaet => "ZUSATZMODALITAET",
            Self::NachweisZahlungsfaehigkeit => "NACHWEIS_ZAHLUNGSFAEHIGKEIT",
            Self::UmstellungEnergieart => "UMSTELLUNG_ENERGIEART",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Voraussetzungen::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Voraussetzungen;
    /// assert_eq!(Voraussetzungen::from_wire("EINZUGSERMAECHTIGUNG"), Ok(Voraussetzungen::Einzugsermaechtigung));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Voraussetzungen::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Voraussetzungen::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "EINZUGSERMAECHTIGUNG" => Ok(Self::Einzugsermaechtigung),
            "ZEITPUNKT" => Ok(Self::Zeitpunkt),
            "LIEFERANBINDUNG_EINE" => Ok(Self::LieferanbindungEine),
            "LIEFERANBINDUNG_ALLE" => Ok(Self::LieferanbindungAlle),
            "GEWERBE" => Ok(Self::Gewerbe),
            "LASTPROFIL" => Ok(Self::Lastprofil),
            "ZAEHLERTYP_GROESSE" => Ok(Self::ZaehlertypGroesse),
            "AUSSCHLUSS_GROSSVERBRAUCHER" => Ok(Self::AusschlussGrossverbraucher),
            "NEUKUNDE" => Ok(Self::Neukunde),
            "BESTIMMTE_VERTRAGSFORMALITAETEN" => Ok(Self::BestimmteVertragsformalitaeten),
            "SELBSTABLESUNG" => Ok(Self::Selbstablesung),
            "ONLINEVORAUSSETZUNG" => Ok(Self::Onlinevoraussetzung),
            "MINDESTUMSATZ" => Ok(Self::Mindestumsatz),
            "ZUSATZPRODUKT" => Ok(Self::Zusatzprodukt),
            "NEUKUNDE_MIT_VORAUSSETZUNGEN" => Ok(Self::NeukundeMitVoraussetzungen),
            "DIREKTVERTRIEB" => Ok(Self::Direktvertrieb),
            "ANSCHLUSSART" => Ok(Self::Anschlussart),
            "ANSCHLUSSWERT" => Ok(Self::Anschlusswert),
            "ALTER_KUNDENANLAGE" => Ok(Self::AlterKundenanlage),
            "ANLAGEBESCHAFFENHEIT" => Ok(Self::Anlagebeschaffenheit),
            "BETRIEBSSTUNDENBEGRENZUNG" => Ok(Self::Betriebsstundenbegrenzung),
            "FREIGABEZEITEN" => Ok(Self::Freigabezeiten),
            "FAMILIENSTRUKTUR" => Ok(Self::Familienstruktur),
            "MITGLIEDSCHAFT" => Ok(Self::Mitgliedschaft),
            "STAATLICHE_FOERDERUNG" => Ok(Self::StaatlicheFoerderung),
            "BESONDERE_VERBRAUCHSSTELLE" => Ok(Self::BesondereVerbrauchsstelle),
            "NIEDRIGENERGIE" => Ok(Self::Niedrigenergie),
            "ORTSTEILE_LIEFERGEBIET" => Ok(Self::OrtsteileLiefergebiet),
            "WAERMEBEDARF_ERDGAS" => Ok(Self::WaermebedarfErdgas),
            "MAX_ZAEHLER_LIEFERSTELLEN" => Ok(Self::MaxZaehlerLieferstellen),
            "LIEFERUNGSBESCHRAENKUNG_GASART" => Ok(Self::LieferungsbeschraenkungGasart),
            "KOMBI_BONI" => Ok(Self::KombiBoni),
            "ALTVERTRAG" => Ok(Self::Altvertrag),
            "VORGESCHRIEBENE_ZUSATZANLAGE" => Ok(Self::VorgeschriebeneZusatzanlage),
            "MEHRERE_ZAEHLER_ABNAHMESTELLEN" => Ok(Self::MehrereZaehlerAbnahmestellen),
            "BESTIMMTER_ABNAHMEFALL" => Ok(Self::BestimmterAbnahmefall),
            "ZUSATZMODALITAET" => Ok(Self::Zusatzmodalitaet),
            "NACHWEIS_ZAHLUNGSFAEHIGKEIT" => Ok(Self::NachweisZahlungsfaehigkeit),
            "UMSTELLUNG_ENERGIEART" => Ok(Self::UmstellungEnergieart),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Voraussetzungen::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Voraussetzungen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Voraussetzungen {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Voraussetzungen::from_wire`].
impl std::str::FromStr for Voraussetzungen {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Voraussetzungen {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Voraussetzungen {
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
impl crate::Bo4eStrict for Voraussetzungen {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Voraussetzungen {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
