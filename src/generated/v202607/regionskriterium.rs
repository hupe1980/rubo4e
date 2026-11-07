#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Klassifizierung der Kriterien für eine regionale Eingrenzung.
#[non_exhaustive]
pub enum Regionskriterium {
    #[cfg_attr(feature = "serde", serde(rename = "BUNDESLANDKENNZIFFER"))]
    Bundeslandkennziffer,
    #[cfg_attr(feature = "serde", serde(rename = "BUNDESLAND_NAME"))]
    BundeslandName,
    #[cfg_attr(feature = "serde", serde(rename = "MARKTGEBIET_NUMMER"))]
    MarktgebietNummer,
    #[cfg_attr(feature = "serde", serde(rename = "MARKTGEBIET_NAME"))]
    MarktgebietName,
    #[cfg_attr(feature = "serde", serde(rename = "REGELGEBIET_NUMMER"))]
    RegelgebietNummer,
    #[cfg_attr(feature = "serde", serde(rename = "REGELGEBIET_NAME"))]
    RegelgebietName,
    #[cfg_attr(feature = "serde", serde(rename = "NETZ_STROM"))]
    NetzStrom,
    #[cfg_attr(feature = "serde", serde(rename = "NETZ_GAS"))]
    NetzGas,
    #[cfg_attr(feature = "serde", serde(rename = "NETZBETREIBER_NUMMER_STROM"))]
    NetzbetreiberNummerStrom,
    #[cfg_attr(feature = "serde", serde(rename = "NETZBETREIBER_NUMMER_GAS"))]
    NetzbetreiberNummerGas,
    #[cfg_attr(feature = "serde", serde(rename = "NETZBETREIBER_NAME_STROM"))]
    NetzbetreiberNameStrom,
    #[cfg_attr(feature = "serde", serde(rename = "NETZBETREIBER_NAME_GAS"))]
    NetzbetreiberNameGas,
    #[cfg_attr(feature = "serde", serde(rename = "BILANZIERUNGS_GEBIET_NUMMER"))]
    BilanzierungsGebietNummer,
    #[cfg_attr(feature = "serde", serde(rename = "MSB_NUMMER"))]
    MsbNummer,
    #[cfg_attr(feature = "serde", serde(rename = "MSB_NAME"))]
    MsbName,
    #[cfg_attr(feature = "serde", serde(rename = "VERSORGER_NUMMER"))]
    VersorgerNummer,
    #[cfg_attr(feature = "serde", serde(rename = "VERSORGER_NAME"))]
    VersorgerName,
    #[cfg_attr(feature = "serde", serde(rename = "GRUNDVERSORGER_NUMMER_STROM"))]
    GrundversorgerNummerStrom,
    #[cfg_attr(feature = "serde", serde(rename = "GRUNDVERSORGER_NAME_STROM"))]
    GrundversorgerNameStrom,
    #[cfg_attr(feature = "serde", serde(rename = "GRUNDVERSORGER_NUMMER_GAS"))]
    GrundversorgerNummerGas,
    #[cfg_attr(feature = "serde", serde(rename = "GRUNDVERSORGER_NAME_GAS"))]
    GrundversorgerNameGas,
    #[cfg_attr(feature = "serde", serde(rename = "KREIS_NAME"))]
    KreisName,
    #[cfg_attr(feature = "serde", serde(rename = "KREISKENNZIFFER"))]
    Kreiskennziffer,
    #[cfg_attr(feature = "serde", serde(rename = "GEMEINDE_NAME"))]
    GemeindeName,
    #[cfg_attr(feature = "serde", serde(rename = "GEMEINDEKENNZIFFER"))]
    Gemeindekennziffer,
    #[cfg_attr(feature = "serde", serde(rename = "POSTLEITZAHL"))]
    Postleitzahl,
    #[cfg_attr(feature = "serde", serde(rename = "ORT"))]
    Ort,
    #[cfg_attr(feature = "serde", serde(rename = "POSTORT"))]
    Postort,
    #[cfg_attr(feature = "serde", serde(rename = "EINWOHNERZAHL_GEMEINDE"))]
    EinwohnerzahlGemeinde,
    #[cfg_attr(feature = "serde", serde(rename = "EINWOHNERZAHL_ORT"))]
    EinwohnerzahlOrt,
    #[cfg_attr(feature = "serde", serde(rename = "PLZ_KM_UMKREIS"))]
    PlzKmUmkreis,
    #[cfg_attr(feature = "serde", serde(rename = "BUNDESWEIT"))]
    Bundesweit,
    #[cfg_attr(feature = "serde", serde(rename = "PLZ_BEREICH"))]
    PlzBereich,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Regionskriterium {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Regionskriterium::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Bundeslandkennziffer,
        Self::BundeslandName,
        Self::MarktgebietNummer,
        Self::MarktgebietName,
        Self::RegelgebietNummer,
        Self::RegelgebietName,
        Self::NetzStrom,
        Self::NetzGas,
        Self::NetzbetreiberNummerStrom,
        Self::NetzbetreiberNummerGas,
        Self::NetzbetreiberNameStrom,
        Self::NetzbetreiberNameGas,
        Self::BilanzierungsGebietNummer,
        Self::MsbNummer,
        Self::MsbName,
        Self::VersorgerNummer,
        Self::VersorgerName,
        Self::GrundversorgerNummerStrom,
        Self::GrundversorgerNameStrom,
        Self::GrundversorgerNummerGas,
        Self::GrundversorgerNameGas,
        Self::KreisName,
        Self::Kreiskennziffer,
        Self::GemeindeName,
        Self::Gemeindekennziffer,
        Self::Postleitzahl,
        Self::Ort,
        Self::Postort,
        Self::EinwohnerzahlGemeinde,
        Self::EinwohnerzahlOrt,
        Self::PlzKmUmkreis,
        Self::Bundesweit,
        Self::PlzBereich,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Regionskriterium::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Regionskriterium`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Regionskriterium::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Regionskriterium;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Regionskriterium::iter_known().count(), Regionskriterium::COUNT);
    /// assert!(Regionskriterium::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Regionskriterium::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Bundeslandkennziffer => "BUNDESLANDKENNZIFFER",
            Self::BundeslandName => "BUNDESLAND_NAME",
            Self::MarktgebietNummer => "MARKTGEBIET_NUMMER",
            Self::MarktgebietName => "MARKTGEBIET_NAME",
            Self::RegelgebietNummer => "REGELGEBIET_NUMMER",
            Self::RegelgebietName => "REGELGEBIET_NAME",
            Self::NetzStrom => "NETZ_STROM",
            Self::NetzGas => "NETZ_GAS",
            Self::NetzbetreiberNummerStrom => "NETZBETREIBER_NUMMER_STROM",
            Self::NetzbetreiberNummerGas => "NETZBETREIBER_NUMMER_GAS",
            Self::NetzbetreiberNameStrom => "NETZBETREIBER_NAME_STROM",
            Self::NetzbetreiberNameGas => "NETZBETREIBER_NAME_GAS",
            Self::BilanzierungsGebietNummer => "BILANZIERUNGS_GEBIET_NUMMER",
            Self::MsbNummer => "MSB_NUMMER",
            Self::MsbName => "MSB_NAME",
            Self::VersorgerNummer => "VERSORGER_NUMMER",
            Self::VersorgerName => "VERSORGER_NAME",
            Self::GrundversorgerNummerStrom => "GRUNDVERSORGER_NUMMER_STROM",
            Self::GrundversorgerNameStrom => "GRUNDVERSORGER_NAME_STROM",
            Self::GrundversorgerNummerGas => "GRUNDVERSORGER_NUMMER_GAS",
            Self::GrundversorgerNameGas => "GRUNDVERSORGER_NAME_GAS",
            Self::KreisName => "KREIS_NAME",
            Self::Kreiskennziffer => "KREISKENNZIFFER",
            Self::GemeindeName => "GEMEINDE_NAME",
            Self::Gemeindekennziffer => "GEMEINDEKENNZIFFER",
            Self::Postleitzahl => "POSTLEITZAHL",
            Self::Ort => "ORT",
            Self::Postort => "POSTORT",
            Self::EinwohnerzahlGemeinde => "EINWOHNERZAHL_GEMEINDE",
            Self::EinwohnerzahlOrt => "EINWOHNERZAHL_ORT",
            Self::PlzKmUmkreis => "PLZ_KM_UMKREIS",
            Self::Bundesweit => "BUNDESWEIT",
            Self::PlzBereich => "PLZ_BEREICH",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Regionskriterium::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Regionskriterium;
    /// assert_eq!(Regionskriterium::from_wire("BUNDESLANDKENNZIFFER"), Ok(Regionskriterium::Bundeslandkennziffer));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Regionskriterium::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Regionskriterium::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "BUNDESLANDKENNZIFFER" => Ok(Self::Bundeslandkennziffer),
            "BUNDESLAND_NAME" => Ok(Self::BundeslandName),
            "MARKTGEBIET_NUMMER" => Ok(Self::MarktgebietNummer),
            "MARKTGEBIET_NAME" => Ok(Self::MarktgebietName),
            "REGELGEBIET_NUMMER" => Ok(Self::RegelgebietNummer),
            "REGELGEBIET_NAME" => Ok(Self::RegelgebietName),
            "NETZ_STROM" => Ok(Self::NetzStrom),
            "NETZ_GAS" => Ok(Self::NetzGas),
            "NETZBETREIBER_NUMMER_STROM" => Ok(Self::NetzbetreiberNummerStrom),
            "NETZBETREIBER_NUMMER_GAS" => Ok(Self::NetzbetreiberNummerGas),
            "NETZBETREIBER_NAME_STROM" => Ok(Self::NetzbetreiberNameStrom),
            "NETZBETREIBER_NAME_GAS" => Ok(Self::NetzbetreiberNameGas),
            "BILANZIERUNGS_GEBIET_NUMMER" => Ok(Self::BilanzierungsGebietNummer),
            "MSB_NUMMER" => Ok(Self::MsbNummer),
            "MSB_NAME" => Ok(Self::MsbName),
            "VERSORGER_NUMMER" => Ok(Self::VersorgerNummer),
            "VERSORGER_NAME" => Ok(Self::VersorgerName),
            "GRUNDVERSORGER_NUMMER_STROM" => Ok(Self::GrundversorgerNummerStrom),
            "GRUNDVERSORGER_NAME_STROM" => Ok(Self::GrundversorgerNameStrom),
            "GRUNDVERSORGER_NUMMER_GAS" => Ok(Self::GrundversorgerNummerGas),
            "GRUNDVERSORGER_NAME_GAS" => Ok(Self::GrundversorgerNameGas),
            "KREIS_NAME" => Ok(Self::KreisName),
            "KREISKENNZIFFER" => Ok(Self::Kreiskennziffer),
            "GEMEINDE_NAME" => Ok(Self::GemeindeName),
            "GEMEINDEKENNZIFFER" => Ok(Self::Gemeindekennziffer),
            "POSTLEITZAHL" => Ok(Self::Postleitzahl),
            "ORT" => Ok(Self::Ort),
            "POSTORT" => Ok(Self::Postort),
            "EINWOHNERZAHL_GEMEINDE" => Ok(Self::EinwohnerzahlGemeinde),
            "EINWOHNERZAHL_ORT" => Ok(Self::EinwohnerzahlOrt),
            "PLZ_KM_UMKREIS" => Ok(Self::PlzKmUmkreis),
            "BUNDESWEIT" => Ok(Self::Bundesweit),
            "PLZ_BEREICH" => Ok(Self::PlzBereich),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Regionskriterium::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Regionskriterium {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Regionskriterium {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Regionskriterium::from_wire`].
impl std::str::FromStr for Regionskriterium {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Regionskriterium {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Regionskriterium {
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
impl crate::Bo4eStrict for Regionskriterium {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Regionskriterium {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
