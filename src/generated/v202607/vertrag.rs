// @generated — do not edit by hand

use super::{
    Bo4eObject, Bo4eTyped, BoTyp, Geschaeftspartner, Sparte, Unterschrift, Vertragsart,
    Vertragskonditionen, Vertragsstatus, Vertragsteil, ZusatzAttribut,
};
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
    garde(custom(crate::validation::v202607::validate_vertrag_dates))
)]
/// Modell für die Abbildung von Vertragsbeziehungen;
/// Das Objekt dient dazu, alle Arten von Verträgen, die in der Energiewirtschaft Verwendung finden, abzubilden.
///
/// > **Note:** [Vertrag JSON Schema](https://json-schema.app/view/%23?url=https://raw.githubusercontent.com/BO4E/BO4E-Schemas/v202607.1.0/src/bo4e_schemas/bo/Vertrag.json)
pub struct Vertrag {
    /// BO4E type discriminant — always `BoTyp::Vertrag` for this struct.
    #[cfg_attr(feature = "serde", serde(rename = "_typ"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(
        feature = "builder",
        builder(default = Some(BoTyp::Vertrag), setter(skip))
    )]
    pub typ: Option<BoTyp>,
    /// Version der BO-Struktur aka "fachliche Versionierung"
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
    /// Beschreibung zum Vertrag
    #[cfg_attr(feature = "serde", serde(rename = "beschreibung"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub beschreibung: Option<String>,
    /// Unterscheidungsmöglichkeiten für die Sparte
    #[cfg_attr(feature = "serde", serde(rename = "sparte"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub sparte: Option<Sparte>,
    /// Unterzeichner des Vertragspartners 1
    #[cfg_attr(feature = "serde", serde(rename = "unterzeichnervp1"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub unterzeichnervp1: Option<Vec<Unterschrift>>,
    /// Unterzeichner des Vertragspartners 2
    #[cfg_attr(feature = "serde", serde(rename = "unterzeichnervp2"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub unterzeichnervp2: Option<Vec<Unterschrift>>,
    /// Hier ist festgelegt, um welche Art von Vertrag es sich handelt.
    #[cfg_attr(feature = "serde", serde(rename = "vertragsart"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub vertragsart: Option<Vertragsart>,
    /// Gibt an, wann der Vertrag beginnt (inklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "vertragsbeginn"))]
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
    pub vertragsbeginn: Option<time::OffsetDateTime>,
    /// Gibt an, wann der Vertrag beginnt (inklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "vertragsbeginn"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(
        feature = "schemars",
        schemars(schema_with = "crate::schema_helpers::datetime_schema")
    )]
    #[cfg(not(feature = "time"))]
    pub vertragsbeginn: Option<String>,
    /// Gibt an, wann der Vertrag (voraussichtlich) endet oder beendet wurde (exklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "vertragsende"))]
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
    pub vertragsende: Option<time::OffsetDateTime>,
    /// Gibt an, wann der Vertrag (voraussichtlich) endet oder beendet wurde (exklusiv)
    #[cfg_attr(feature = "serde", serde(rename = "vertragsende"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "serde", serde(default))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(
        feature = "schemars",
        schemars(schema_with = "crate::schema_helpers::datetime_schema")
    )]
    #[cfg(not(feature = "time"))]
    pub vertragsende: Option<String>,
    /// Festlegungen zu Laufzeiten und Kündigungsfristen
    #[cfg_attr(feature = "serde", serde(rename = "vertragskonditionen"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub vertragskonditionen: Option<Vertragskonditionen>,
    /// Eine im Verwendungskontext eindeutige Nummer für den Vertrag
    #[cfg_attr(feature = "serde", serde(rename = "vertragsnummer"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub vertragsnummer: Option<String>,
    /// Der "erstgenannte" Vertragspartner.
    /// In der Regel der Aussteller des Vertrags.
    /// Beispiel: "Vertrag zwischen Vertragspartner 1 ..."
    #[cfg_attr(feature = "serde", serde(rename = "vertragspartner1"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub vertragspartner1: Option<Box<Geschaeftspartner>>,
    /// Der "zweitgenannte" Vertragspartner.
    /// In der Regel der Empfänger des Vertrags.
    /// Beispiel "Vertrag zwischen Vertragspartner 1 und Vertragspartner 2".
    #[cfg_attr(feature = "serde", serde(rename = "vertragspartner2"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub vertragspartner2: Option<Box<Geschaeftspartner>>,
    /// Gibt den Status des Vertrags an
    #[cfg_attr(feature = "serde", serde(rename = "vertragsstatus"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub vertragsstatus: Option<Vertragsstatus>,
    /// Der Vertragsteil wird dazu verwendet, eine vertragliche Leistung in Bezug zu einer Lokation
    /// (Markt- oder Messlokation) festzulegen.
    #[cfg_attr(feature = "serde", serde(rename = "vertragsteile"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub vertragsteile: Option<Vec<Vertragsteil>>,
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
impl Default for Vertrag {
    fn default() -> Self {
        Self {
            typ: Some(BoTyp::Vertrag),
            version: Some("202607.1.0".to_owned()),
            id: Default::default(),
            beschreibung: Default::default(),
            sparte: Default::default(),
            unterzeichnervp1: Default::default(),
            unterzeichnervp2: Default::default(),
            vertragsart: Default::default(),
            vertragsbeginn: Default::default(),
            vertragsende: Default::default(),
            vertragskonditionen: Default::default(),
            vertragsnummer: Default::default(),
            vertragspartner1: Default::default(),
            vertragspartner2: Default::default(),
            vertragsstatus: Default::default(),
            vertragsteile: Default::default(),
            zusatz_attribute: Default::default(),
            _additional: Default::default(),
        }
    }
}
impl Bo4eTyped for Vertrag {
    type Typ = BoTyp;
    const TYP: BoTyp = BoTyp::Vertrag;
    const TYP_WIRE: &'static str = "VERTRAG";
    const SCHEMA_VERSION: &'static str = "202607.1.0";
    const SCHEMA_SERIES: &'static str = "202607";
}
impl crate::bo4e_typed_sealed::Sealed for Vertrag {}
impl Bo4eObject for Vertrag {}
impl crate::bo4e_object_sealed::Sealed for Vertrag {}
#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for Vertrag {
    const EXPECTED_TYP: Option<&'static str> = Some(<Self as Bo4eTyped>::TYP_WIRE);
    fn stated_typ(&self) -> Option<&str> {
        self.typ.as_ref().map(|t| t.as_wire())
    }
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {
        source.read()
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for Vertrag {}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensionData for Vertrag {
    const SCHEMA_FIELDS: &'static [&'static str] = &[
        "_typ",
        "_version",
        "_id",
        "beschreibung",
        "sparte",
        "unterzeichnervp1",
        "unterzeichnervp2",
        "vertragsart",
        "vertragsbeginn",
        "vertragsende",
        "vertragskonditionen",
        "vertragsnummer",
        "vertragspartner1",
        "vertragspartner2",
        "vertragsstatus",
        "vertragsteile",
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
impl std::fmt::Display for Vertrag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json) => f.write_str(&json),
            Err(e) => write!(f, "<Vertrag: serialization error: {e}>"),
        }
    }
}
impl crate::Bo4eStrict for Vertrag {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<crate::strict::UnknownEnumValue>) {
        if let Some(typ) = self.typ.as_ref().filter(|t| **t != Self::TYP) {
            out.push(crate::strict::UnknownEnumValue::new(
                &crate::strict::field_path(path, "_typ"),
                typ.as_wire(),
            ));
        }
        if let Some(v) = &self.sparte {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "sparte"),
                out,
            );
        }
        if let Some(items) = &self.unterzeichnervp1 {
            let child = crate::strict::field_path(path, "unterzeichnervp1");
            for (i, item) in items.iter().enumerate() {
                crate::Bo4eStrict::collect_unknown_enums(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
        if let Some(items) = &self.unterzeichnervp2 {
            let child = crate::strict::field_path(path, "unterzeichnervp2");
            for (i, item) in items.iter().enumerate() {
                crate::Bo4eStrict::collect_unknown_enums(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
        if let Some(v) = &self.vertragsart {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "vertragsart"),
                out,
            );
        }
        if let Some(v) = &self.vertragskonditionen {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "vertragskonditionen"),
                out,
            );
        }
        if let Some(v) = &self.vertragspartner1 {
            crate::Bo4eStrict::collect_unknown_enums(
                &**v,
                &crate::strict::field_path(path, "vertragspartner1"),
                out,
            );
        }
        if let Some(v) = &self.vertragspartner2 {
            crate::Bo4eStrict::collect_unknown_enums(
                &**v,
                &crate::strict::field_path(path, "vertragspartner2"),
                out,
            );
        }
        if let Some(v) = &self.vertragsstatus {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "vertragsstatus"),
                out,
            );
        }
        if let Some(items) = &self.vertragsteile {
            let child = crate::strict::field_path(path, "vertragsteile");
            for (i, item) in items.iter().enumerate() {
                crate::Bo4eStrict::collect_unknown_enums(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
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
impl crate::json::Bo4eExtensions for Vertrag {
    fn collect_extension_paths(&self, path: &str, out: &mut Vec<String>) {
        for key in self._additional.keys() {
            out.push(crate::strict::extension_path(path, key));
        }
        if let Some(items) = &self.unterzeichnervp1 {
            let child = crate::strict::field_path(path, "unterzeichnervp1");
            for (i, item) in items.iter().enumerate() {
                crate::json::Bo4eExtensions::collect_extension_paths(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
        if let Some(items) = &self.unterzeichnervp2 {
            let child = crate::strict::field_path(path, "unterzeichnervp2");
            for (i, item) in items.iter().enumerate() {
                crate::json::Bo4eExtensions::collect_extension_paths(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
        if let Some(v) = &self.vertragskonditionen {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "vertragskonditionen"),
                out,
            );
        }
        if let Some(v) = &self.vertragspartner1 {
            crate::json::Bo4eExtensions::collect_extension_paths(
                &**v,
                &crate::strict::field_path(path, "vertragspartner1"),
                out,
            );
        }
        if let Some(v) = &self.vertragspartner2 {
            crate::json::Bo4eExtensions::collect_extension_paths(
                &**v,
                &crate::strict::field_path(path, "vertragspartner2"),
                out,
            );
        }
        if let Some(items) = &self.vertragsteile {
            let child = crate::strict::field_path(path, "vertragsteile");
            for (i, item) in items.iter().enumerate() {
                crate::json::Bo4eExtensions::collect_extension_paths(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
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
impl crate::zusatz_attribut::HasZusatzAttribute for Vertrag {
    fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>> {
        self.zusatz_attribute.as_ref()
    }
    fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>> {
        &mut self.zusatz_attribute
    }
}
