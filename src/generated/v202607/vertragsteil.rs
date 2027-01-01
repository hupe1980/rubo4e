// @generated — do not edit by hand

use super::{Bo4eComponent, Bo4eTyped, ComTyp, Menge, ZusatzAttribut};
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(feature = "json"), derive(Eq, Hash))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "builder", derive(typed_builder::TypedBuilder))]
#[cfg_attr(feature = "validate", derive(garde::Validate))]
#[cfg_attr(feature = "validate", garde(allow_unvalidated))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
#[cfg_attr(
    all(feature = "validate", feature = "versioned", feature = "time"),
    garde(custom(crate::validation::v202607::validate_vertragsteil_dates))
)]
/// Abbildung für einen Vertragsteil. Der Vertragsteil wird dazu verwendet,
/// eine vertragliche Leistung in Bezug zu einer Lokation (Markt- oder Messlokation) festzulegen.
///
/// > **Note:** [Vertragsteil JSON Schema](https://json-schema.app/view/%23?url=https://raw.githubusercontent.com/BO4E/BO4E-Schemas/v202607.1.0/src/bo4e_schemas/com/Vertragsteil.json)
pub struct Vertragsteil {
    /// BO4E type discriminant — always `ComTyp::Vertragsteil` for this struct.
    #[cfg_attr(feature = "serde", serde(rename = "_typ"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(
        feature = "builder",
        builder(default = Some(ComTyp::Vertragsteil), setter(skip))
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
    /// Der Identifier für diejenigen Markt- oder Messlokation, die zu diesem Vertragsteil gehören.
    /// Verträge für mehrere Lokationen werden mit mehreren Vertragsteilen abgebildet
    #[cfg_attr(feature = "serde", serde(rename = "lokation"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub lokation: Option<String>,
    /// Für die Lokation festgelegte maximale Abnahmemenge (exklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "maximaleAbnahmemenge"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub maximale_abnahmemenge: Option<Menge>,
    /// Für die Lokation festgelegte Mindestabnahmemenge (inklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "minimaleAbnahmemenge"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub minimale_abnahmemenge: Option<Menge>,
    /// Für die Lokation festgeschriebene Abnahmemenge
    #[cfg_attr(feature = "serde", serde(rename = "vertraglichFixierteMenge"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub vertraglich_fixierte_menge: Option<Menge>,
    /// Start der Gültigkeit des Vertragsteils (inklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "vertragsteilbeginn"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "schemars",
        schemars(schema_with = "crate::schema_helpers::datetime_schema")
    )]
    #[cfg_attr(
        all(feature = "serde", feature = "time"),
        serde(with = "time::serde::rfc3339::option")
    )]
    #[cfg(feature = "time")]
    pub vertragsteilbeginn: Option<time::OffsetDateTime>,
    /// Start der Gültigkeit des Vertragsteils (inklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "vertragsteilbeginn"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(
        feature = "schemars",
        schemars(schema_with = "crate::schema_helpers::datetime_schema")
    )]
    #[cfg(not(feature = "time"))]
    pub vertragsteilbeginn: Option<String>,
    /// Ende der Gültigkeit des Vertragsteils (exklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "vertragsteilende"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "schemars",
        schemars(schema_with = "crate::schema_helpers::datetime_schema")
    )]
    #[cfg_attr(
        all(feature = "serde", feature = "time"),
        serde(with = "time::serde::rfc3339::option")
    )]
    #[cfg(feature = "time")]
    pub vertragsteilende: Option<time::OffsetDateTime>,
    /// Ende der Gültigkeit des Vertragsteils (exklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "vertragsteilende"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(
        feature = "schemars",
        schemars(schema_with = "crate::schema_helpers::datetime_schema")
    )]
    #[cfg(not(feature = "time"))]
    pub vertragsteilende: Option<String>,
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
impl Default for Vertragsteil {
    fn default() -> Self {
        Self {
            typ: Some(ComTyp::Vertragsteil),
            version: Some("202607.1.0".to_owned()),
            id: Default::default(),
            lokation: Default::default(),
            maximale_abnahmemenge: Default::default(),
            minimale_abnahmemenge: Default::default(),
            vertraglich_fixierte_menge: Default::default(),
            vertragsteilbeginn: Default::default(),
            vertragsteilende: Default::default(),
            zusatz_attribute: Default::default(),
            _additional: Default::default(),
        }
    }
}
impl Bo4eTyped for Vertragsteil {
    type Typ = ComTyp;
    const TYP: ComTyp = ComTyp::Vertragsteil;
    const TYP_WIRE: &'static str = "VERTRAGSTEIL";
    const SCHEMA_VERSION: &'static str = "202607.1.0";
    const SCHEMA_SERIES: &'static str = "202607";
}
impl crate::bo4e_typed_sealed::Sealed for Vertragsteil {}
impl Bo4eComponent for Vertragsteil {}
impl crate::bo4e_component_sealed::Sealed for Vertragsteil {}
#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for Vertragsteil {
    const EXPECTED_TYP: Option<&'static str> = Some(<Self as Bo4eTyped>::TYP_WIRE);
    fn stated_typ(&self) -> Option<&str> {
        self.typ.as_ref().map(|t| t.as_wire())
    }
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {
        source.read()
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for Vertragsteil {}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensionData for Vertragsteil {
    const SCHEMA_FIELDS: &'static [&'static str] = &[
        "_typ",
        "_version",
        "_id",
        "lokation",
        "maximaleAbnahmemenge",
        "minimaleAbnahmemenge",
        "vertraglichFixierteMenge",
        "vertragsteilbeginn",
        "vertragsteilende",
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
impl std::fmt::Display for Vertragsteil {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json) => f.write_str(&json),
            Err(e) => write!(f, "<Vertragsteil: serialization error: {e}>"),
        }
    }
}
impl crate::Bo4eStrict for Vertragsteil {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<crate::strict::UnknownEnumValue>) {
        if let Some(typ) = self.typ.as_ref().filter(|t| **t != Self::TYP) {
            out.push(crate::strict::UnknownEnumValue::new(
                &crate::strict::field_path(path, "_typ"),
                typ.as_wire(),
            ));
        }
        if let Some(v) = &self.maximale_abnahmemenge {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "maximaleAbnahmemenge"),
                out,
            );
        }
        if let Some(v) = &self.minimale_abnahmemenge {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "minimaleAbnahmemenge"),
                out,
            );
        }
        if let Some(v) = &self.vertraglich_fixierte_menge {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "vertraglichFixierteMenge"),
                out,
            );
        }
        if let Some(items) = &self.zusatz_attribute {
            let child = crate::strict::field_path(path, "zusatzAttribute");
            for (i, item) in items.iter().enumerate() {
                crate::Bo4eStrict::collect_unknown_enums(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensions for Vertragsteil {
    fn collect_extension_paths(&self, path: &str, out: &mut Vec<String>) {
        for key in self._additional.keys() {
            out.push(crate::strict::extension_path(path, key));
        }
        if let Some(v) = &self.maximale_abnahmemenge {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "maximaleAbnahmemenge"),
                out,
            );
        }
        if let Some(v) = &self.minimale_abnahmemenge {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "minimaleAbnahmemenge"),
                out,
            );
        }
        if let Some(v) = &self.vertraglich_fixierte_menge {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "vertraglichFixierteMenge"),
                out,
            );
        }
        if let Some(items) = &self.zusatz_attribute {
            let child = crate::strict::field_path(path, "zusatzAttribute");
            for (i, item) in items.iter().enumerate() {
                crate::json::Bo4eExtensions::collect_extension_paths(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
    }
}
impl crate::zusatz_attribut::HasZusatzAttribute for Vertragsteil {
    fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>> {
        self.zusatz_attribute.as_ref()
    }
    fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>> {
        &mut self.zusatz_attribute
    }
}
