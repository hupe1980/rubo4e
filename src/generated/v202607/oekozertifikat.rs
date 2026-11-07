#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Zertifikate für Ökostrom von verschiedenen Herausgebern.
#[non_exhaustive]
pub enum Oekozertifikat {
    #[cfg_attr(feature = "serde", serde(rename = "CMS_EE01"))]
    CmsEe01,
    #[cfg_attr(feature = "serde", serde(rename = "CMS_EE02"))]
    CmsEe02,
    #[cfg_attr(feature = "serde", serde(rename = "EECS"))]
    Eecs,
    #[cfg_attr(feature = "serde", serde(rename = "FRAUNHOFER"))]
    Fraunhofer,
    #[cfg_attr(feature = "serde", serde(rename = "BET"))]
    Bet,
    #[cfg_attr(feature = "serde", serde(rename = "KLIMA_INVEST"))]
    KlimaInvest,
    #[cfg_attr(feature = "serde", serde(rename = "LGA"))]
    Lga,
    #[cfg_attr(feature = "serde", serde(rename = "FREIBERG"))]
    Freiberg,
    #[cfg_attr(feature = "serde", serde(rename = "RECS"))]
    Recs,
    #[cfg_attr(feature = "serde", serde(rename = "REGS_EGL"))]
    RegsEgl,
    #[cfg_attr(feature = "serde", serde(rename = "TUEV"))]
    Tuev,
    #[cfg_attr(feature = "serde", serde(rename = "TUEV_HESSEN"))]
    TuevHessen,
    #[cfg_attr(feature = "serde", serde(rename = "TUEV_NORD"))]
    TuevNord,
    #[cfg_attr(feature = "serde", serde(rename = "TUEV_RHEINLAND"))]
    TuevRheinland,
    #[cfg_attr(feature = "serde", serde(rename = "TUEV_SUED"))]
    TuevSued,
    #[cfg_attr(feature = "serde", serde(rename = "TUEV_SUED_EE01"))]
    TuevSuedEe01,
    #[cfg_attr(feature = "serde", serde(rename = "TUEV_SUED_EE02"))]
    TuevSuedEe02,
    /// Unknown or future variant — produced when deserializing a value
    /// that is not yet known to this version of the library.
    #[cfg_attr(feature = "serde", serde(other, rename = "UNKNOWN"))]
    Unknown,
}
impl Oekozertifikat {
    /// All variants defined by the BO4E schema, in declaration order.
    ///
    /// Excludes the forward-compatibility [`Oekozertifikat::Unknown`] catch-all, so this
    /// is exactly the set of values that appear on the wire. Use it to drift-guard
    /// SQL `CHECK` lists and mappings.
    pub const VARIANTS: &'static [Self] = &[
        Self::CmsEe01,
        Self::CmsEe02,
        Self::Eecs,
        Self::Fraunhofer,
        Self::Bet,
        Self::KlimaInvest,
        Self::Lga,
        Self::Freiberg,
        Self::Recs,
        Self::RegsEgl,
        Self::Tuev,
        Self::TuevHessen,
        Self::TuevNord,
        Self::TuevRheinland,
        Self::TuevSued,
        Self::TuevSuedEe01,
        Self::TuevSuedEe02,
    ];
    /// Number of schema-defined variants (equal to `VARIANTS.len()`), excluding the
    /// [`Oekozertifikat::Unknown`] catch-all.  Stable for this schema version.
    pub const COUNT: usize = Self::VARIANTS.len();
    /// Returns an iterator over all **known** variants of `Oekozertifikat`.
    ///
    /// Yields only variants that correspond to values defined in the BO4E schema
    /// (i.e. [`Self::VARIANTS`]), never the [`Oekozertifikat::Unknown`] catch-all.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Oekozertifikat;
    /// // Never yields the `Unknown` catch-all, so the count matches `COUNT`.
    /// assert_eq!(Oekozertifikat::iter_known().count(), Oekozertifikat::COUNT);
    /// assert!(Oekozertifikat::iter_known().all(|v| v.is_known()));
    /// ```
    pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
        Self::VARIANTS.iter().copied()
    }
    /// Returns the canonical BO4E wire string (SCREAMING_SNAKE_CASE) for this value.
    ///
    /// [`Oekozertifikat::Unknown`] renders as `"UNKNOWN"`, matching its serialized form.
    pub const fn as_wire(&self) -> &'static str {
        match self {
            Self::CmsEe01 => "CMS_EE01",
            Self::CmsEe02 => "CMS_EE02",
            Self::Eecs => "EECS",
            Self::Fraunhofer => "FRAUNHOFER",
            Self::Bet => "BET",
            Self::KlimaInvest => "KLIMA_INVEST",
            Self::Lga => "LGA",
            Self::Freiberg => "FREIBERG",
            Self::Recs => "RECS",
            Self::RegsEgl => "REGS_EGL",
            Self::Tuev => "TUEV",
            Self::TuevHessen => "TUEV_HESSEN",
            Self::TuevNord => "TUEV_NORD",
            Self::TuevRheinland => "TUEV_RHEINLAND",
            Self::TuevSued => "TUEV_SUED",
            Self::TuevSuedEe01 => "TUEV_SUED_EE01",
            Self::TuevSuedEe02 => "TUEV_SUED_EE02",
            Self::Unknown => "UNKNOWN",
        }
    }
    /// **Strictly** parses a BO4E wire string into a known variant.
    ///
    /// Unlike the lenient `serde` path — which maps any unrecognized value (a typo,
    /// a legacy code, or a value from a newer schema) to [`Oekozertifikat::Unknown`] —
    /// this, like [`FromStr`](std::str::FromStr), returns
    /// [`Err`](crate::error::UnknownVariant) for values not defined in this schema
    /// version, including the literal `"UNKNOWN"`.  Use it at the ingest boundary to
    /// reject bad values instead of silently degrading them.
    ///
    /// # Example
    /// ```
    /// # use rubo4e::current::Oekozertifikat;
    /// assert_eq!(Oekozertifikat::from_wire("CMS_EE01"), Ok(Oekozertifikat::CmsEe01));
    /// // Out-of-schema values are rejected rather than degraded:
    /// assert!(Oekozertifikat::from_wire("NOT_A_REAL_VALUE").is_err());
    /// // …including the `Unknown` catch-all's own wire spelling:
    /// assert!(Oekozertifikat::from_wire("UNKNOWN").is_err());
    /// ```
    pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
        match s {
            "CMS_EE01" => Ok(Self::CmsEe01),
            "CMS_EE02" => Ok(Self::CmsEe02),
            "EECS" => Ok(Self::Eecs),
            "FRAUNHOFER" => Ok(Self::Fraunhofer),
            "BET" => Ok(Self::Bet),
            "KLIMA_INVEST" => Ok(Self::KlimaInvest),
            "LGA" => Ok(Self::Lga),
            "FREIBERG" => Ok(Self::Freiberg),
            "RECS" => Ok(Self::Recs),
            "REGS_EGL" => Ok(Self::RegsEgl),
            "TUEV" => Ok(Self::Tuev),
            "TUEV_HESSEN" => Ok(Self::TuevHessen),
            "TUEV_NORD" => Ok(Self::TuevNord),
            "TUEV_RHEINLAND" => Ok(Self::TuevRheinland),
            "TUEV_SUED" => Ok(Self::TuevSued),
            "TUEV_SUED_EE01" => Ok(Self::TuevSuedEe01),
            "TUEV_SUED_EE02" => Ok(Self::TuevSuedEe02),
            other => Err(crate::error::UnknownVariant::new(other)),
        }
    }
    /// Returns `true` if this value is the forward-compatibility
    /// [`Oekozertifikat::Unknown`] catch-all (an out-of-schema value).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
    /// Returns `true` if this value is a known, schema-defined variant.
    pub const fn is_known(&self) -> bool {
        !self.is_unknown()
    }
}
impl std::fmt::Display for Oekozertifikat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_wire())
    }
}
impl AsRef<str> for Oekozertifikat {
    fn as_ref(&self) -> &str {
        self.as_wire()
    }
}
/// Strict: accepts exactly the wire values defined in this schema version and
/// rejects anything else, including `"UNKNOWN"`. Same as
/// [`Oekozertifikat::from_wire`].
impl std::str::FromStr for Oekozertifikat {
    type Err = crate::error::UnknownVariant;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_wire(s)
    }
}
#[cfg(feature = "versioned")]
impl crate::bo4e_enum_sealed::Sealed for Oekozertifikat {}
#[cfg(feature = "versioned")]
impl crate::Bo4eEnum for Oekozertifikat {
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
impl crate::Bo4eStrict for Oekozertifikat {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<String>) {
        if self.is_unknown() {
            out.push(path.to_owned());
        }
    }
}
#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Oekozertifikat {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;
        proptest::sample::select(Self::VARIANTS.to_vec()).boxed()
    }
}
