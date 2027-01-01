// @generated — do not edit by hand

use super::{
    Bo4eComponent, Bo4eTyped, ComTyp, Messpreistyp, Preis, Tarifkalkulationsmethode, Tarifpreis,
    ZusatzAttribut,
};
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(feature = "json"), derive(Eq, Hash))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "builder", derive(typed_builder::TypedBuilder))]
#[cfg_attr(feature = "validate", derive(garde::Validate))]
#[cfg_attr(feature = "validate", garde(allow_unvalidated))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// In dieser Komponente sind die Berechnungsparameter für die Ermittlung der Tarifkosten zusammengefasst.
///
/// > **Note:** [Tarifberechnungsparameter JSON Schema](https://json-schema.app/view/%23?url=https://raw.githubusercontent.com/BO4E/BO4E-Schemas/v202607.1.0/src/bo4e_schemas/com/Tarifberechnungsparameter.json)
pub struct Tarifberechnungsparameter {
    /// BO4E type discriminant — always `ComTyp::Tarifberechnungsparameter` for this struct.
    #[cfg_attr(feature = "serde", serde(rename = "_typ"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(
        feature = "builder",
        builder(default = Some(ComTyp::Tarifberechnungsparameter), setter(skip))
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
    /// Gibt an, wie die Einzelpreise des Tarifes zu verarbeiten sind
    #[cfg_attr(feature = "serde", serde(rename = "berechnungsmethode"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub berechnungsmethode: Option<Tarifkalkulationsmethode>,
    /// Höchstpreis für den Durchschnitts-Arbeitspreis HT
    #[cfg_attr(feature = "serde", serde(rename = "hoechstpreisHT"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub hoechstpreis_ht: Option<Preis>,
    /// Höchstpreis für den Durchschnitts-Arbeitspreis NT
    #[cfg_attr(feature = "serde", serde(rename = "hoechstpreisNT"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub hoechstpreis_nt: Option<Preis>,
    /// True, falls der Messpreis im Grundpreis (GP) enthalten ist
    #[cfg_attr(feature = "serde", serde(rename = "istMesspreisInGrundpreisEnthalten"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub ist_messpreis_in_grundpreis_enthalten: Option<bool>,
    /// True, falls bei der Bildung des Durchschnittspreises für die Höchst- und Mindestpreisbetrachtung der Messpreis mit
    /// berücksichtigt wird
    #[cfg_attr(feature = "serde", serde(rename = "istMesspreisZuBeruecksichtigen"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub ist_messpreis_zu_beruecksichtigen: Option<bool>,
    /// Im Preis bereits eingeschlossene Leistung (für Gas)
    #[cfg_attr(feature = "serde", serde(rename = "kwInklusive"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(deserialize_with = "crate::decimal_serde::deserialize")
    )]
    #[cfg(feature = "decimal")]
    pub kw_inklusive: Option<rust_decimal::Decimal>,
    /// Im Preis bereits eingeschlossene Leistung (für Gas)
    #[cfg_attr(feature = "serde", serde(rename = "kwInklusive"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(deserialize_with = "crate::decimal_serde::deserialize")
    )]
    #[cfg(not(feature = "decimal"))]
    pub kw_inklusive: Option<String>,
    /// Intervall, indem die über "kwInklusive" hinaus abgenommene Leistung kostenpflichtig wird (z.B. je 5 kW 20 EURO)
    #[cfg_attr(feature = "serde", serde(rename = "kwWeitereMengen"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(deserialize_with = "crate::decimal_serde::deserialize")
    )]
    #[cfg(feature = "decimal")]
    pub kw_weitere_mengen: Option<rust_decimal::Decimal>,
    /// Intervall, indem die über "kwInklusive" hinaus abgenommene Leistung kostenpflichtig wird (z.B. je 5 kW 20 EURO)
    #[cfg_attr(feature = "serde", serde(rename = "kwWeitereMengen"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(
        feature = "serde",
        serde(deserialize_with = "crate::decimal_serde::deserialize")
    )]
    #[cfg(not(feature = "decimal"))]
    pub kw_weitere_mengen: Option<String>,
    /// Typ des Messpreises
    #[cfg_attr(feature = "serde", serde(rename = "messpreistyp"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub messpreistyp: Option<Messpreistyp>,
    /// Mindestpreis für den Durchschnitts-Arbeitspreis
    #[cfg_attr(feature = "serde", serde(rename = "mindestpreis"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub mindestpreis: Option<Preis>,
    #[cfg_attr(feature = "serde", serde(rename = "zusatzAttribute"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub zusatz_attribute: Option<Vec<ZusatzAttribut>>,
    /// Liste mit zusätzlichen Preisen, beispielsweise Messpreise und/oder Leistungspreise
    #[cfg_attr(feature = "serde", serde(rename = "zusatzpreise"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub zusatzpreise: Option<Vec<Tarifpreis>>,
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
impl Default for Tarifberechnungsparameter {
    fn default() -> Self {
        Self {
            typ: Some(ComTyp::Tarifberechnungsparameter),
            version: Some("202607.1.0".to_owned()),
            id: Default::default(),
            berechnungsmethode: Default::default(),
            hoechstpreis_ht: Default::default(),
            hoechstpreis_nt: Default::default(),
            ist_messpreis_in_grundpreis_enthalten: Default::default(),
            ist_messpreis_zu_beruecksichtigen: Default::default(),
            kw_inklusive: Default::default(),
            kw_weitere_mengen: Default::default(),
            messpreistyp: Default::default(),
            mindestpreis: Default::default(),
            zusatz_attribute: Default::default(),
            zusatzpreise: Default::default(),
            _additional: Default::default(),
        }
    }
}
impl Bo4eTyped for Tarifberechnungsparameter {
    type Typ = ComTyp;
    const TYP: ComTyp = ComTyp::Tarifberechnungsparameter;
    const TYP_WIRE: &'static str = "TARIFBERECHNUNGSPARAMETER";
    const SCHEMA_VERSION: &'static str = "202607.1.0";
    const SCHEMA_SERIES: &'static str = "202607";
}
impl crate::bo4e_typed_sealed::Sealed for Tarifberechnungsparameter {}
impl Bo4eComponent for Tarifberechnungsparameter {}
impl crate::bo4e_component_sealed::Sealed for Tarifberechnungsparameter {}
#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for Tarifberechnungsparameter {
    const EXPECTED_TYP: Option<&'static str> = Some(<Self as Bo4eTyped>::TYP_WIRE);
    fn stated_typ(&self) -> Option<&str> {
        self.typ.as_ref().map(|t| t.as_wire())
    }
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {
        source.read()
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for Tarifberechnungsparameter {}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensionData for Tarifberechnungsparameter {
    const SCHEMA_FIELDS: &'static [&'static str] = &[
        "_typ",
        "_version",
        "_id",
        "berechnungsmethode",
        "hoechstpreisHT",
        "hoechstpreisNT",
        "istMesspreisInGrundpreisEnthalten",
        "istMesspreisZuBeruecksichtigen",
        "kwInklusive",
        "kwWeitereMengen",
        "messpreistyp",
        "mindestpreis",
        "zusatzAttribute",
        "zusatzpreise",
    ];
    fn extension_data(&self) -> &crate::LimitedExtensionMap {
        &self._additional
    }
    fn extension_data_mut(&mut self) -> &mut crate::LimitedExtensionMap {
        &mut self._additional
    }
}
#[cfg(feature = "json")]
impl std::fmt::Display for Tarifberechnungsparameter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json) => f.write_str(&json),
            Err(e) => write!(f, "<Tarifberechnungsparameter: serialization error: {e}>"),
        }
    }
}
impl crate::Bo4eStrict for Tarifberechnungsparameter {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<crate::strict::UnknownEnumValue>) {
        if let Some(typ) = self.typ.as_ref().filter(|t| **t != Self::TYP) {
            out.push(crate::strict::UnknownEnumValue::new(
                &crate::strict::field_path(path, "_typ"),
                typ.as_wire(),
            ));
        }
        if let Some(v) = &self.berechnungsmethode {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "berechnungsmethode"),
                out,
            );
        }
        if let Some(v) = &self.hoechstpreis_ht {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "hoechstpreisHT"),
                out,
            );
        }
        if let Some(v) = &self.hoechstpreis_nt {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "hoechstpreisNT"),
                out,
            );
        }
        if let Some(v) = &self.messpreistyp {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "messpreistyp"),
                out,
            );
        }
        if let Some(v) = &self.mindestpreis {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "mindestpreis"),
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
        if let Some(items) = &self.zusatzpreise {
            let child = crate::strict::field_path(path, "zusatzpreise");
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
impl crate::json::Bo4eExtensions for Tarifberechnungsparameter {
    fn collect_extension_paths(&self, path: &str, out: &mut Vec<String>) {
        for key in self._additional.keys() {
            out.push(crate::strict::extension_path(path, key));
        }
        if let Some(v) = &self.hoechstpreis_ht {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "hoechstpreisHT"),
                out,
            );
        }
        if let Some(v) = &self.hoechstpreis_nt {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "hoechstpreisNT"),
                out,
            );
        }
        if let Some(v) = &self.mindestpreis {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "mindestpreis"),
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
        if let Some(items) = &self.zusatzpreise {
            let child = crate::strict::field_path(path, "zusatzpreise");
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
impl crate::zusatz_attribut::HasZusatzAttribute for Tarifberechnungsparameter {
    fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>> {
        self.zusatz_attribute.as_ref()
    }
    fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>> {
        &mut self.zusatz_attribute
    }
}
