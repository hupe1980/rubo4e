#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Abbildung verschiedener in der INVOIC angegebenen Rechnungstypen.
#[non_exhaustive]
pub enum NetznutzungRechnungstyp {
    #[cfg_attr(feature = "serde", serde(rename = "ABSCHLUSSRECHNUNG"))]
    Abschlussrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "ABSCHLAGSRECHNUNG"))]
    Abschlagsrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "TURNUSRECHNUNG"))]
    Turnusrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "MONATSRECHNUNG"))]
    Monatsrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "WIMRECHNUNG"))]
    Wimrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "ZWISCHENRECHNUNG"))]
    Zwischenrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "INTEGRIERTE_13TE_RECHNUNG"))]
    Integrierte13TeRechnung,
    #[cfg_attr(feature = "serde", serde(rename = "ZUSAETZLICHE_13TE_RECHNUNG"))]
    Zusaetzliche13TeRechnung,
    #[cfg_attr(feature = "serde", serde(rename = "MEHRMINDERMENGENRECHNUNG"))]
    Mehrmindermengenrechnung,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl NetznutzungRechnungstyp {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`NetznutzungRechnungstyp::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Abschlussrechnung,
        Self::Abschlagsrechnung,
        Self::Turnusrechnung,
        Self::Monatsrechnung,
        Self::Wimrechnung,
        Self::Zwischenrechnung,
        Self::Integrierte13TeRechnung,
        Self::Zusaetzliche13TeRechnung,
        Self::Mehrmindermengenrechnung,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`NetznutzungRechnungstyp::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `NetznutzungRechnungstyp`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`NetznutzungRechnungstyp::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::NetznutzungRechnungstyp;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(NetznutzungRechnungstyp::iter_known().count(), NetznutzungRechnungstyp::COUNT);
    /// assert!(NetznutzungRechnungstyp::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`NetznutzungRechnungstyp::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Abschlussrechnung => "ABSCHLUSSRECHNUNG",
            Self::Abschlagsrechnung => "ABSCHLAGSRECHNUNG",
            Self::Turnusrechnung => "TURNUSRECHNUNG",
            Self::Monatsrechnung => "MONATSRECHNUNG",
            Self::Wimrechnung => "WIMRECHNUNG",
            Self::Zwischenrechnung => "ZWISCHENRECHNUNG",
            Self::Integrierte13TeRechnung => "INTEGRIERTE_13TE_RECHNUNG",
            Self::Zusaetzliche13TeRechnung => "ZUSAETZLICHE_13TE_RECHNUNG",
            Self::Mehrmindermengenrechnung => "MEHRMINDERMENGENRECHNUNG",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`NetznutzungRechnungstyp::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::NetznutzungRechnungstyp;
    /// assert_eq!(NetznutzungRechnungstyp::from_wire("ABSCHLUSSRECHNUNG"), Ok(NetznutzungRechnungstyp::Abschlussrechnung));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(NetznutzungRechnungstyp::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(NetznutzungRechnungstyp::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "ABSCHLUSSRECHNUNG" => Ok(Self::Abschlussrechnung),
            "ABSCHLAGSRECHNUNG" => Ok(Self::Abschlagsrechnung),
            "TURNUSRECHNUNG" => Ok(Self::Turnusrechnung),
            "MONATSRECHNUNG" => Ok(Self::Monatsrechnung),
            "WIMRECHNUNG" => Ok(Self::Wimrechnung),
            "ZWISCHENRECHNUNG" => Ok(Self::Zwischenrechnung),
            "INTEGRIERTE_13TE_RECHNUNG" => Ok(Self::Integrierte13TeRechnung),
            "ZUSAETZLICHE_13TE_RECHNUNG" => Ok(Self::Zusaetzliche13TeRechnung),
            "MEHRMINDERMENGENRECHNUNG" => Ok(Self::Mehrmindermengenrechnung),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`NetznutzungRechnungstyp::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for NetznutzungRechnungstyp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for NetznutzungRechnungstyp {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`NetznutzungRechnungstyp::from_wire`].
impl std::str::FromStr for NetznutzungRechnungstyp {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for NetznutzungRechnungstyp {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for NetznutzungRechnungstyp {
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
impl crate::Bo4eStrict for NetznutzungRechnungstyp {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for NetznutzungRechnungstyp {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
