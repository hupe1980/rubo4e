#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// List of possible Gebiettypen.
#[non_exhaustive]
pub enum Gebiettyp {
    #[cfg_attr(feature = "serde", serde(rename = "REGELZONE"))]
    Regelzone,
    #[cfg_attr(feature = "serde", serde(rename = "MARKTGEBIET"))]
    Marktgebiet,
    #[cfg_attr(feature = "serde", serde(rename = "BILANZIERUNGSGEBIET"))]
    Bilanzierungsgebiet,
    #[cfg_attr(feature = "serde", serde(rename = "VERTEILNETZ"))]
    Verteilnetz,
    #[cfg_attr(feature = "serde", serde(rename = "TRANSPORTNETZ"))]
    Transportnetz,
    #[cfg_attr(feature = "serde", serde(rename = "REGIONALNETZ"))]
    Regionalnetz,
    #[cfg_attr(feature = "serde", serde(rename = "AREALNETZ"))]
    Arealnetz,
    #[cfg_attr(feature = "serde", serde(rename = "GRUNDVERSORGUNGSGEBIET"))]
    Grundversorgungsgebiet,
    #[cfg_attr(feature = "serde", serde(rename = "VERSORGUNGSGEBIET"))]
    Versorgungsgebiet,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Gebiettyp {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Gebiettyp::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Regelzone,
        Self::Marktgebiet,
        Self::Bilanzierungsgebiet,
        Self::Verteilnetz,
        Self::Transportnetz,
        Self::Regionalnetz,
        Self::Arealnetz,
        Self::Grundversorgungsgebiet,
        Self::Versorgungsgebiet,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Gebiettyp::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Gebiettyp`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Gebiettyp::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Gebiettyp;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Gebiettyp::iter_known().count(), Gebiettyp::COUNT);
    /// assert!(Gebiettyp::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Gebiettyp::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Regelzone => "REGELZONE",
            Self::Marktgebiet => "MARKTGEBIET",
            Self::Bilanzierungsgebiet => "BILANZIERUNGSGEBIET",
            Self::Verteilnetz => "VERTEILNETZ",
            Self::Transportnetz => "TRANSPORTNETZ",
            Self::Regionalnetz => "REGIONALNETZ",
            Self::Arealnetz => "AREALNETZ",
            Self::Grundversorgungsgebiet => "GRUNDVERSORGUNGSGEBIET",
            Self::Versorgungsgebiet => "VERSORGUNGSGEBIET",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Gebiettyp::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Gebiettyp;
    /// assert_eq!(Gebiettyp::from_wire("REGELZONE"), Ok(Gebiettyp::Regelzone));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Gebiettyp::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Gebiettyp::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "REGELZONE" => Ok(Self::Regelzone),
            "MARKTGEBIET" => Ok(Self::Marktgebiet),
            "BILANZIERUNGSGEBIET" => Ok(Self::Bilanzierungsgebiet),
            "VERTEILNETZ" => Ok(Self::Verteilnetz),
            "TRANSPORTNETZ" => Ok(Self::Transportnetz),
            "REGIONALNETZ" => Ok(Self::Regionalnetz),
            "AREALNETZ" => Ok(Self::Arealnetz),
            "GRUNDVERSORGUNGSGEBIET" => Ok(Self::Grundversorgungsgebiet),
            "VERSORGUNGSGEBIET" => Ok(Self::Versorgungsgebiet),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Gebiettyp::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Gebiettyp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Gebiettyp {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Gebiettyp::from_wire`].
impl std::str::FromStr for Gebiettyp {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Gebiettyp {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Gebiettyp {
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
impl crate::Bo4eStrict for Gebiettyp {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Gebiettyp {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
