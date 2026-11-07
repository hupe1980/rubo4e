#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Abbildung verschiedener Rechnungstypen zur Kennzeichnung von Rechnungen
///
/// # Correction / reversal invoices
///
/// BO4E does not model a Korrektur/Storno value in this enum.  The sanctioned
/// representation is a process label carried as a `ZusatzAttribut` on the
/// `Rechnung` (e.g. `rechnungsart = "KORREKTURRECHNUNG"`) rather than a
/// dedicated `Rechnungstyp` variant.  This is an upstream BO4E modelling gap;
/// if a future schema introduces a correction value it will surface here.
#[cfg_attr(
    feature = "schemars",
    schemars(
        description = "Abbildung verschiedener Rechnungstypen zur Kennzeichnung von Rechnungen"
    )
)]
#[cfg_attr(
    feature = "utoipa",
    schema(
        description = "Abbildung verschiedener Rechnungstypen zur Kennzeichnung von Rechnungen"
    )
)]
#[non_exhaustive]
pub enum Rechnungstyp {
    #[cfg_attr(feature = "serde", serde(rename = "ENDKUNDENRECHNUNG"))]
    Endkundenrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "NETZNUTZUNGSRECHNUNG"))]
    Netznutzungsrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "MEHRMINDERMENGENRECHNUNG"))]
    Mehrmindermengenrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "MESSSTELLENBETRIEBSRECHNUNG"))]
    Messstellenbetriebsrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "BESCHAFFUNGSRECHNUNG"))]
    Beschaffungsrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "AUSGLEICHSENERGIERECHNUNG"))]
    Ausgleichsenergierechnung,
    #[cfg_attr(feature = "serde", serde(rename = "ABSCHLUSSRECHNUNG"))]
    Abschlussrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "ABSCHLAGSRECHNUNG"))]
    Abschlagsrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "TURNUSRECHNUNG"))]
    Turnusrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "MONATSRECHNUNG"))]
    Monatsrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "ZWISCHENRECHNUNG"))]
    Zwischenrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "INTEGRIERTE_13TE_RECHNUNG"))]
    Integrierte13TeRechnung,
    #[cfg_attr(feature = "serde", serde(rename = "ZUSAETZLICHE_13TE_RECHNUNG"))]
    Zusaetzliche13TeRechnung,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Rechnungstyp {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Rechnungstyp::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Endkundenrechnung,
        Self::Netznutzungsrechnung,
        Self::Mehrmindermengenrechnung,
        Self::Messstellenbetriebsrechnung,
        Self::Beschaffungsrechnung,
        Self::Ausgleichsenergierechnung,
        Self::Abschlussrechnung,
        Self::Abschlagsrechnung,
        Self::Turnusrechnung,
        Self::Monatsrechnung,
        Self::Zwischenrechnung,
        Self::Integrierte13TeRechnung,
        Self::Zusaetzliche13TeRechnung,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Rechnungstyp::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Rechnungstyp`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Rechnungstyp::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Rechnungstyp;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Rechnungstyp::iter_known().count(), Rechnungstyp::COUNT);
    /// assert!(Rechnungstyp::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Rechnungstyp::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Endkundenrechnung => "ENDKUNDENRECHNUNG",
            Self::Netznutzungsrechnung => "NETZNUTZUNGSRECHNUNG",
            Self::Mehrmindermengenrechnung => "MEHRMINDERMENGENRECHNUNG",
            Self::Messstellenbetriebsrechnung => "MESSSTELLENBETRIEBSRECHNUNG",
            Self::Beschaffungsrechnung => "BESCHAFFUNGSRECHNUNG",
            Self::Ausgleichsenergierechnung => "AUSGLEICHSENERGIERECHNUNG",
            Self::Abschlussrechnung => "ABSCHLUSSRECHNUNG",
            Self::Abschlagsrechnung => "ABSCHLAGSRECHNUNG",
            Self::Turnusrechnung => "TURNUSRECHNUNG",
            Self::Monatsrechnung => "MONATSRECHNUNG",
            Self::Zwischenrechnung => "ZWISCHENRECHNUNG",
            Self::Integrierte13TeRechnung => "INTEGRIERTE_13TE_RECHNUNG",
            Self::Zusaetzliche13TeRechnung => "ZUSAETZLICHE_13TE_RECHNUNG",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Rechnungstyp::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Rechnungstyp;
    /// assert_eq!(Rechnungstyp::from_wire("ENDKUNDENRECHNUNG"), Ok(Rechnungstyp::Endkundenrechnung));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Rechnungstyp::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Rechnungstyp::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "ENDKUNDENRECHNUNG" => Ok(Self::Endkundenrechnung),
            "NETZNUTZUNGSRECHNUNG" => Ok(Self::Netznutzungsrechnung),
            "MEHRMINDERMENGENRECHNUNG" => Ok(Self::Mehrmindermengenrechnung),
            "MESSSTELLENBETRIEBSRECHNUNG" => Ok(Self::Messstellenbetriebsrechnung),
            "BESCHAFFUNGSRECHNUNG" => Ok(Self::Beschaffungsrechnung),
            "AUSGLEICHSENERGIERECHNUNG" => Ok(Self::Ausgleichsenergierechnung),
            "ABSCHLUSSRECHNUNG" => Ok(Self::Abschlussrechnung),
            "ABSCHLAGSRECHNUNG" => Ok(Self::Abschlagsrechnung),
            "TURNUSRECHNUNG" => Ok(Self::Turnusrechnung),
            "MONATSRECHNUNG" => Ok(Self::Monatsrechnung),
            "ZWISCHENRECHNUNG" => Ok(Self::Zwischenrechnung),
            "INTEGRIERTE_13TE_RECHNUNG" => Ok(Self::Integrierte13TeRechnung),
            "ZUSAETZLICHE_13TE_RECHNUNG" => Ok(Self::Zusaetzliche13TeRechnung),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Rechnungstyp::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Rechnungstyp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Rechnungstyp {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Rechnungstyp::from_wire`].
impl std::str::FromStr for Rechnungstyp {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Rechnungstyp {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Rechnungstyp {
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
impl crate::Bo4eStrict for Rechnungstyp {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Rechnungstyp {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
