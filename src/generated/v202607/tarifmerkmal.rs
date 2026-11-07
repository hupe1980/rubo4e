#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Produktmerkmale im Zusammenhang mit der Tarifdefinition.
#[non_exhaustive]
pub enum Tarifmerkmal {
    #[cfg_attr(feature = "serde", serde(rename = "STANDARD"))]
    Standard,
    #[cfg_attr(feature = "serde", serde(rename = "VORKASSE"))]
    Vorkasse,
    #[cfg_attr(feature = "serde", serde(rename = "PAKET"))]
    Paket,
    #[cfg_attr(feature = "serde", serde(rename = "KOMBI"))]
    Kombi,
    #[cfg_attr(feature = "serde", serde(rename = "FESTPREIS"))]
    Festpreis,
    #[cfg_attr(feature = "serde", serde(rename = "BAUSTROM"))]
    Baustrom,
    #[cfg_attr(feature = "serde", serde(rename = "HAUSLICHT"))]
    Hauslicht,
    #[cfg_attr(feature = "serde", serde(rename = "HEIZSTROM"))]
    Heizstrom,
    #[cfg_attr(feature = "serde", serde(rename = "ONLINE"))]
    Online,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Tarifmerkmal {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Tarifmerkmal::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Standard,
        Self::Vorkasse,
        Self::Paket,
        Self::Kombi,
        Self::Festpreis,
        Self::Baustrom,
        Self::Hauslicht,
        Self::Heizstrom,
        Self::Online,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Tarifmerkmal::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Tarifmerkmal`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Tarifmerkmal::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Tarifmerkmal;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Tarifmerkmal::iter_known().count(), Tarifmerkmal::COUNT);
    /// assert!(Tarifmerkmal::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Tarifmerkmal::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Standard => "STANDARD",
            Self::Vorkasse => "VORKASSE",
            Self::Paket => "PAKET",
            Self::Kombi => "KOMBI",
            Self::Festpreis => "FESTPREIS",
            Self::Baustrom => "BAUSTROM",
            Self::Hauslicht => "HAUSLICHT",
            Self::Heizstrom => "HEIZSTROM",
            Self::Online => "ONLINE",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Tarifmerkmal::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Tarifmerkmal;
    /// assert_eq!(Tarifmerkmal::from_wire("STANDARD"), Ok(Tarifmerkmal::Standard));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Tarifmerkmal::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Tarifmerkmal::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "STANDARD" => Ok(Self::Standard),
            "VORKASSE" => Ok(Self::Vorkasse),
            "PAKET" => Ok(Self::Paket),
            "KOMBI" => Ok(Self::Kombi),
            "FESTPREIS" => Ok(Self::Festpreis),
            "BAUSTROM" => Ok(Self::Baustrom),
            "HAUSLICHT" => Ok(Self::Hauslicht),
            "HEIZSTROM" => Ok(Self::Heizstrom),
            "ONLINE" => Ok(Self::Online),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Tarifmerkmal::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Tarifmerkmal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Tarifmerkmal {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Tarifmerkmal::from_wire`].
impl std::str::FromStr for Tarifmerkmal {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Tarifmerkmal {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Tarifmerkmal {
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
impl crate::Bo4eStrict for Tarifmerkmal {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Tarifmerkmal {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
