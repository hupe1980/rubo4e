// @generated — do not edit by hand

use super::{Bo4eComponent, Bo4eTyped, ComTyp, Steuerart, Waehrungscode, ZusatzAttribut};
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(feature = "json"), derive(Eq, Hash))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "builder", derive(typed_builder::TypedBuilder))]
#[cfg_attr(feature = "validate", derive(garde::Validate))]
#[cfg_attr(feature = "validate", garde(allow_unvalidated))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Abbildung eines Steuerbetrages.
///
/// > **Note:** [Steuerbetrag JSON Schema](https://json-schema.app/view/%23?url=https://raw.githubusercontent.com/BO4E/BO4E-Schemas/v202607.1.0/src/bo4e_schemas/com/Steuerbetrag.json)
pub struct Steuerbetrag {
    /// BO4E type discriminant — always `ComTyp::Steuerbetrag` for this struct.
    #[cfg_attr(feature = "serde", serde(rename = "_typ"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(
        feature = "builder",
        builder(default = Some(ComTyp::Steuerbetrag), setter(skip))
    )]
    pub typ: Option<ComTyp>,
    /// Version der COM-Struktur aka "fachliche Versionierung"
    #[cfg_attr(feature = "serde", serde(rename = "_version"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(
        feature = "builder",
        builder(default = Some("202607.1.0".to_owned()), setter(into))
    )]
    pub version: Option<String>,
    /// Eine generische ID, die für eigene Zwecke genutzt werden kann.
    /// Z.B. könnten hier UUIDs aus einer Datenbank stehen oder URLs zu einem Backend-System.
    #[cfg_attr(feature = "serde", serde(rename = "_id"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub id: Option<String>,
    /// Nettobetrag für den die Steuer berechnet wurde. Z.B. 100
    #[cfg_attr(feature = "serde", serde(rename = "basiswert"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(
            serialize_with = "crate::decimal_serde::serialize",
            deserialize_with = "crate::decimal_serde::deserialize"
        )
    )]
    #[cfg(feature = "decimal")]
    pub basiswert: Option<rust_decimal::Decimal>,
    /// Nettobetrag für den die Steuer berechnet wurde. Z.B. 100
    #[cfg_attr(feature = "serde", serde(rename = "basiswert"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(
            serialize_with = "crate::decimal_serde::serialize",
            deserialize_with = "crate::decimal_serde::deserialize"
        )
    )]
    #[cfg(not(feature = "decimal"))]
    pub basiswert: Option<String>,
    /// Kennzeichnung der Steuerart, bzw. Verfahrens.
    #[cfg_attr(feature = "serde", serde(rename = "steuerart"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub steuerart: Option<Steuerart>,
    /// Angabe des Steuersatzes in %
    #[cfg_attr(feature = "serde", serde(rename = "steuersatz"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(
            serialize_with = "crate::decimal_serde::serialize",
            deserialize_with = "crate::decimal_serde::deserialize"
        )
    )]
    #[cfg(feature = "decimal")]
    pub steuersatz: Option<rust_decimal::Decimal>,
    /// Angabe des Steuersatzes in %
    #[cfg_attr(feature = "serde", serde(rename = "steuersatz"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(
            serialize_with = "crate::decimal_serde::serialize",
            deserialize_with = "crate::decimal_serde::deserialize"
        )
    )]
    #[cfg(not(feature = "decimal"))]
    pub steuersatz: Option<String>,
    /// Aus dem Basiswert berechnete Steuer. Z.B. 19 (bei UST_19)
    #[cfg_attr(feature = "serde", serde(rename = "steuerwert"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(
            serialize_with = "crate::decimal_serde::serialize",
            deserialize_with = "crate::decimal_serde::deserialize"
        )
    )]
    #[cfg(feature = "decimal")]
    pub steuerwert: Option<rust_decimal::Decimal>,
    /// Aus dem Basiswert berechnete Steuer. Z.B. 19 (bei UST_19)
    #[cfg_attr(feature = "serde", serde(rename = "steuerwert"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(
            serialize_with = "crate::decimal_serde::serialize",
            deserialize_with = "crate::decimal_serde::deserialize"
        )
    )]
    #[cfg(not(feature = "decimal"))]
    pub steuerwert: Option<String>,
    /// Währung. Z.B. Euro.
    #[cfg_attr(feature = "serde", serde(rename = "waehrungscode"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub waehrungscode: Option<Waehrungscode>,
    #[cfg_attr(feature = "serde", serde(rename = "zusatzAttribute"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub zusatz_attribute: Option<Vec<ZusatzAttribut>>,
    /// Unknown JSON fields captured during deserialization for round-trip preservation.
    /// `None` when no unknown fields were present (zero heap allocation).
    #[cfg_attr(feature = "json", serde(flatten))]
    #[cfg_attr(
        feature = "json",
        serde(skip_serializing_if = "crate::json::ext_map_is_empty")
    )]
    #[cfg_attr(not(feature = "json"), serde(skip))]
    #[cfg_attr(feature = "builder", builder(default, setter(skip)))]
    #[doc(hidden)]
    pub _additional: crate::LimitedExtensionMap,
}
impl Default for Steuerbetrag {
    fn default() -> Self {
        Self {
            typ: Some(ComTyp::Steuerbetrag),
            version: Some("202607.1.0".to_owned()),
            id: Default::default(),
            basiswert: Default::default(),
            steuerart: Default::default(),
            steuersatz: Default::default(),
            steuerwert: Default::default(),
            waehrungscode: Default::default(),
            zusatz_attribute: Default::default(),
            _additional: Default::default(),
        }
    }
}
impl Bo4eTyped for Steuerbetrag {
    type Typ = ComTyp;
    const TYP: ComTyp = ComTyp::Steuerbetrag;
    const TYP_WIRE: &'static str = "STEUERBETRAG";
    const SCHEMA_VERSION: &'static str = "202607.1.0";
    const SCHEMA_SERIES: &'static str = "202607";
}
impl crate::bo4e_typed_sealed::Sealed for Steuerbetrag {}
impl Bo4eComponent for Steuerbetrag {}
impl crate::bo4e_component_sealed::Sealed for Steuerbetrag {}
#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for Steuerbetrag {
    const EXPECTED_TYP: Option<&'static str> = Some(<Self as Bo4eTyped>::TYP_WIRE);
    fn stated_typ(&self) -> Option<&str> {
        self.typ.as_ref().map(|t| t.as_wire())
    }
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {
        source.read()
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for Steuerbetrag {}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensionData for Steuerbetrag {
    const SCHEMA_FIELDS: &'static [&'static str] = &[
        "_typ",
        "_version",
        "_id",
        "basiswert",
        "steuerart",
        "steuersatz",
        "steuerwert",
        "waehrungscode",
        "zusatzAttribute",
    ];
    fn extension_data(&self) -> &crate::LimitedExtensionMap {
        &self._additional
    }
    fn extension_data_mut(&mut self) -> &mut crate::LimitedExtensionMap {
        &mut self._additional
    }
}
#[cfg(feature = "json")]
impl std::fmt::Display for Steuerbetrag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json) => f.write_str(&json),
            Err(e) => write!(f, "<Steuerbetrag: serialization error: {e}>"),
        }
    }
}
impl crate::Bo4eStrict for Steuerbetrag {
    fn collect_unknown_enums(
        &self,
        path: &crate::strict::Path<'_>,
        out: &mut Vec<crate::strict::UnknownEnumValue>,
    ) {
        if let Some(typ) = self.typ.as_ref().filter(|t| **t != Self::TYP) {
            out.push(crate::strict::UnknownEnumValue::new(
                &path.field("_typ"),
                typ.as_wire(),
            ));
        }
        if let Some(v) = &self.steuerart {
            crate::Bo4eStrict::collect_unknown_enums(v, &path.field("steuerart"), out);
        }
        if let Some(v) = &self.waehrungscode {
            crate::Bo4eStrict::collect_unknown_enums(v, &path.field("waehrungscode"), out);
        }
        if let Some(items) = &self.zusatz_attribute {
            let child = path.field("zusatzAttribute");
            for (i, item) in items.iter().enumerate() {
                crate::Bo4eStrict::collect_unknown_enums(item, &child.index(i), out);
            }
        }
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensions for Steuerbetrag {
    fn collect_extension_paths(&self, path: &crate::strict::Path<'_>, out: &mut Vec<String>) {
        for key in self._additional.keys() {
            out.push(path.extension(key));
        }
        if let Some(items) = &self.zusatz_attribute {
            let child = path.field("zusatzAttribute");
            for (i, item) in items.iter().enumerate() {
                crate::json::Bo4eExtensions::collect_extension_paths(item, &child.index(i), out);
            }
        }
    }
}
impl crate::zusatz_attribut::HasZusatzAttribute for Steuerbetrag {
    fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>> {
        self.zusatz_attribute.as_ref()
    }
    fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>> {
        &mut self.zusatz_attribute
    }
}
