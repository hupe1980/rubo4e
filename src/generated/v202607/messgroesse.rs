#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Gibt die physikalische Größe an, die gemessen wurde.
#[non_exhaustive]
pub enum Messgroesse {
    #[cfg_attr(feature = "serde", serde(rename = "STROM"))]
    Strom,
    #[cfg_attr(feature = "serde", serde(rename = "SPANNUNG"))]
    Spannung,
    #[cfg_attr(feature = "serde", serde(rename = "WIRKLEISTUNG"))]
    Wirkleistung,
    #[cfg_attr(feature = "serde", serde(rename = "BLINDLEISTUNG"))]
    Blindleistung,
    #[cfg_attr(feature = "serde", serde(rename = "DRUCK"))]
    Druck,
    #[cfg_attr(feature = "serde", serde(rename = "LASTGANG"))]
    Lastgang,
    #[cfg_attr(feature = "serde", serde(rename = "LASTPROFIL"))]
    Lastprofil,
    #[cfg_attr(feature = "serde", serde(rename = "TEMPERATUR"))]
    Temperatur,
    #[cfg_attr(feature = "serde", serde(rename = "ZZAHL"))]
    Zzahl,
    #[cfg_attr(feature = "serde", serde(rename = "BRENNWERT"))]
    Brennwert,
    #[cfg_attr(feature = "serde", serde(rename = "GRADTZAGSZAHLEN"))]
    Gradtzagszahlen,
    #[cfg_attr(feature = "serde", serde(rename = "VOLUMENSTROM"))]
    Volumenstrom,
    #[cfg_attr(feature = "serde", serde(rename = "PHASENWINKEL"))]
    Phasenwinkel,
    #[cfg_attr(feature = "serde", serde(rename = "LEISTUNGSFAKTOR"))]
    Leistungsfaktor,
    #[cfg_attr(feature = "serde", serde(rename = "FREQUENZ"))]
    Frequenz,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Messgroesse {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Messgroesse::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Strom,
        Self::Spannung,
        Self::Wirkleistung,
        Self::Blindleistung,
        Self::Druck,
        Self::Lastgang,
        Self::Lastprofil,
        Self::Temperatur,
        Self::Zzahl,
        Self::Brennwert,
        Self::Gradtzagszahlen,
        Self::Volumenstrom,
        Self::Phasenwinkel,
        Self::Leistungsfaktor,
        Self::Frequenz,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Messgroesse::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Messgroesse`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Messgroesse::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Messgroesse;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Messgroesse::iter_known().count(), Messgroesse::COUNT);
    /// assert!(Messgroesse::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Messgroesse::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Strom => "STROM",
            Self::Spannung => "SPANNUNG",
            Self::Wirkleistung => "WIRKLEISTUNG",
            Self::Blindleistung => "BLINDLEISTUNG",
            Self::Druck => "DRUCK",
            Self::Lastgang => "LASTGANG",
            Self::Lastprofil => "LASTPROFIL",
            Self::Temperatur => "TEMPERATUR",
            Self::Zzahl => "ZZAHL",
            Self::Brennwert => "BRENNWERT",
            Self::Gradtzagszahlen => "GRADTZAGSZAHLEN",
            Self::Volumenstrom => "VOLUMENSTROM",
            Self::Phasenwinkel => "PHASENWINKEL",
            Self::Leistungsfaktor => "LEISTUNGSFAKTOR",
            Self::Frequenz => "FREQUENZ",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Messgroesse::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Messgroesse;
    /// assert_eq!(Messgroesse::from_wire("STROM"), Ok(Messgroesse::Strom));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Messgroesse::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Messgroesse::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "STROM" => Ok(Self::Strom),
            "SPANNUNG" => Ok(Self::Spannung),
            "WIRKLEISTUNG" => Ok(Self::Wirkleistung),
            "BLINDLEISTUNG" => Ok(Self::Blindleistung),
            "DRUCK" => Ok(Self::Druck),
            "LASTGANG" => Ok(Self::Lastgang),
            "LASTPROFIL" => Ok(Self::Lastprofil),
            "TEMPERATUR" => Ok(Self::Temperatur),
            "ZZAHL" => Ok(Self::Zzahl),
            "BRENNWERT" => Ok(Self::Brennwert),
            "GRADTZAGSZAHLEN" => Ok(Self::Gradtzagszahlen),
            "VOLUMENSTROM" => Ok(Self::Volumenstrom),
            "PHASENWINKEL" => Ok(Self::Phasenwinkel),
            "LEISTUNGSFAKTOR" => Ok(Self::Leistungsfaktor),
            "FREQUENZ" => Ok(Self::Frequenz),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Messgroesse::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Messgroesse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Messgroesse {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Messgroesse::from_wire`].
impl std::str::FromStr for Messgroesse {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Messgroesse {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Messgroesse {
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
impl crate::Bo4eStrict for Messgroesse {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Messgroesse {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
