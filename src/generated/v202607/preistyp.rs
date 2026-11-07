#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Aufschlüsselung der Preistypen in Tarifen.
#[non_exhaustive]
pub enum Preistyp {
    #[cfg_attr(feature = "serde", serde(rename = "GRUNDPREIS"))]
    Grundpreis,
    #[cfg_attr(feature = "serde", serde(rename = "ARBEITSPREIS_EINTARIF"))]
    ArbeitspreisEintarif,
    #[cfg_attr(feature = "serde", serde(rename = "ARBEITSPREIS_HT"))]
    ArbeitspreisHt,
    #[cfg_attr(feature = "serde", serde(rename = "ARBEITSPREIS_NT"))]
    ArbeitspreisNt,
    #[cfg_attr(feature = "serde", serde(rename = "LEISTUNGSPREIS"))]
    Leistungspreis,
    #[cfg_attr(feature = "serde", serde(rename = "MESSPREIS"))]
    Messpreis,
    #[cfg_attr(feature = "serde", serde(rename = "ENTGELT_ABLESUNG"))]
    EntgeltAblesung,
    #[cfg_attr(feature = "serde", serde(rename = "ENTGELT_ABRECHNUNG"))]
    EntgeltAbrechnung,
    #[cfg_attr(feature = "serde", serde(rename = "ENTGELT_MSB"))]
    EntgeltMsb,
    #[cfg_attr(feature = "serde", serde(rename = "PROVISION"))]
    Provision,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Preistyp {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Preistyp::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::Grundpreis,
        Self::ArbeitspreisEintarif,
        Self::ArbeitspreisHt,
        Self::ArbeitspreisNt,
        Self::Leistungspreis,
        Self::Messpreis,
        Self::EntgeltAblesung,
        Self::EntgeltAbrechnung,
        Self::EntgeltMsb,
        Self::Provision,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Preistyp::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Preistyp`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Preistyp::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Preistyp;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Preistyp::iter_known().count(), Preistyp::COUNT);
    /// assert!(Preistyp::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Preistyp::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::Grundpreis => "GRUNDPREIS",
            Self::ArbeitspreisEintarif => "ARBEITSPREIS_EINTARIF",
            Self::ArbeitspreisHt => "ARBEITSPREIS_HT",
            Self::ArbeitspreisNt => "ARBEITSPREIS_NT",
            Self::Leistungspreis => "LEISTUNGSPREIS",
            Self::Messpreis => "MESSPREIS",
            Self::EntgeltAblesung => "ENTGELT_ABLESUNG",
            Self::EntgeltAbrechnung => "ENTGELT_ABRECHNUNG",
            Self::EntgeltMsb => "ENTGELT_MSB",
            Self::Provision => "PROVISION",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Preistyp::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Preistyp;
    /// assert_eq!(Preistyp::from_wire("GRUNDPREIS"), Ok(Preistyp::Grundpreis));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Preistyp::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Preistyp::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "GRUNDPREIS" => Ok(Self::Grundpreis),
            "ARBEITSPREIS_EINTARIF" => Ok(Self::ArbeitspreisEintarif),
            "ARBEITSPREIS_HT" => Ok(Self::ArbeitspreisHt),
            "ARBEITSPREIS_NT" => Ok(Self::ArbeitspreisNt),
            "LEISTUNGSPREIS" => Ok(Self::Leistungspreis),
            "MESSPREIS" => Ok(Self::Messpreis),
            "ENTGELT_ABLESUNG" => Ok(Self::EntgeltAblesung),
            "ENTGELT_ABRECHNUNG" => Ok(Self::EntgeltAbrechnung),
            "ENTGELT_MSB" => Ok(Self::EntgeltMsb),
            "PROVISION" => Ok(Self::Provision),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Preistyp::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Preistyp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Preistyp {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Preistyp::from_wire`].
impl std::str::FromStr for Preistyp {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Preistyp {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Preistyp {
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
impl crate::Bo4eStrict for Preistyp {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Preistyp {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
