// @generated — do not edit by hand

use super::{
    Bo4eObject, Bo4eTyped, BoTyp, EMobilitaetsart, Erzeugungsart, Lokationszuordnung, Menge,
    Speicherart, TechnischeRessourceNutzung, TechnischeRessourceVerbrauchsart, Waermenutzung,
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
/// Object containing information about a technische Ressource
///
/// > **Note:** [TechnischeRessource JSON Schema](https://json-schema.app/view/%23?url=https://raw.githubusercontent.com/BO4E/BO4E-Schemas/v202607.1.0/src/bo4e_schemas/bo/TechnischeRessource.json)
pub struct TechnischeRessource {
    /// BO4E type discriminant — always `BoTyp::TechnischeRessource` for this struct.
    #[cfg_attr(feature = "serde", serde(rename = "_typ"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(
        feature = "builder",
        builder(default = Some(BoTyp::TechnischeRessource), setter(skip))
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
    /// Art der E-Mobilität
    #[cfg_attr(feature = "serde", serde(rename = "emobilitaetsart"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub emobilitaetsart: Option<EMobilitaetsart>,
    /// Art der Erzeugung der Energie
    #[cfg_attr(feature = "serde", serde(rename = "erzeugungsart"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub erzeugungsart: Option<Erzeugungsart>,
    /// Fernschaltbarkeit
    #[cfg_attr(feature = "serde", serde(rename = "istFernschaltbar"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub ist_fernschaltbar: Option<bool>,
    /// Unterbrechbarkeit
    #[cfg_attr(feature = "serde", serde(rename = "istUnterbrechbar"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub ist_unterbrechbar: Option<bool>,
    /// Lokationsbuendel Code, der die Funktion dieses BOs an der Lokationsbuendelstruktur beschreibt.
    #[cfg_attr(feature = "serde", serde(rename = "lokationsbuendelObjektcode"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub lokationsbuendel_objektcode: Option<String>,
    /// Lokationszuordnung, um bspw. die zugehörigen Messlokationen anzugeben
    #[cfg_attr(feature = "serde", serde(rename = "lokationszuordnungen"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub lokationszuordnungen: Option<Vec<Box<Lokationszuordnung>>>,
    /// Nennleistung (Abgabe)
    #[cfg_attr(feature = "serde", serde(rename = "nennleistungabgabe"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub nennleistungabgabe: Option<Menge>,
    /// Nennleistung (Aufnahme)
    #[cfg_attr(feature = "serde", serde(rename = "nennleistungaufnahme"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub nennleistungaufnahme: Option<Menge>,
    /// Art des Speichers
    #[cfg_attr(feature = "serde", serde(rename = "speicherart"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub speicherart: Option<Speicherart>,
    /// Speicherkapazität
    #[cfg_attr(feature = "serde", serde(rename = "speicherkapazitaet"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub speicherkapazitaet: Option<Menge>,
    /// Identifikationsnummer einer technischen Ressource
    #[cfg_attr(feature = "serde", serde(rename = "technischeRessourceId"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub technische_ressource_id: Option<crate::identifiers::TrId>,
    /// Art und Nutzung der technischen Ressource
    #[cfg_attr(feature = "serde", serde(rename = "technischeRessourceNutzung"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub technische_ressource_nutzung: Option<TechnischeRessourceNutzung>,
    /// Verbrauchsart der technischen Ressource
    #[cfg_attr(feature = "serde", serde(rename = "technischeRessourceVerbrauchsart"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub technische_ressource_verbrauchsart: Option<TechnischeRessourceVerbrauchsart>,
    /// Vorgelagerte Messlokation ID
    #[cfg_attr(feature = "serde", serde(rename = "vorgelagerteMesslokationId"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub vorgelagerte_messlokation_id: Option<crate::identifiers::MeloId>,
    /// Wärmenutzung
    #[cfg_attr(feature = "serde", serde(rename = "waermenutzung"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub waermenutzung: Option<Waermenutzung>,
    /// Referenz auf die der technischen Ressource zugeordneten Marktlokation
    #[cfg_attr(feature = "serde", serde(rename = "zugeordneteMarktlokationId"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub zugeordnete_marktlokation_id: Option<crate::identifiers::MaloId>,
    /// Referenz auf die der technischen Ressource zugeordneten Steuerbaren Ressource
    #[cfg_attr(feature = "serde", serde(rename = "zugeordneteSteuerbareRessourceId"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub zugeordnete_steuerbare_ressource_id: Option<crate::identifiers::SrId>,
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
impl Default for TechnischeRessource {
    fn default() -> Self {
        Self {
            typ: Some(BoTyp::TechnischeRessource),
            version: Some("202607.1.0".to_owned()),
            id: Default::default(),
            emobilitaetsart: Default::default(),
            erzeugungsart: Default::default(),
            ist_fernschaltbar: Default::default(),
            ist_unterbrechbar: Default::default(),
            lokationsbuendel_objektcode: Default::default(),
            lokationszuordnungen: Default::default(),
            nennleistungabgabe: Default::default(),
            nennleistungaufnahme: Default::default(),
            speicherart: Default::default(),
            speicherkapazitaet: Default::default(),
            technische_ressource_id: Default::default(),
            technische_ressource_nutzung: Default::default(),
            technische_ressource_verbrauchsart: Default::default(),
            vorgelagerte_messlokation_id: Default::default(),
            waermenutzung: Default::default(),
            zugeordnete_marktlokation_id: Default::default(),
            zugeordnete_steuerbare_ressource_id: Default::default(),
            zusatz_attribute: Default::default(),
            _additional: Default::default(),
        }
    }
}
impl Bo4eTyped for TechnischeRessource {
    type Typ = BoTyp;
    const TYP: BoTyp = BoTyp::TechnischeRessource;
    const TYP_WIRE: &'static str = "TECHNISCHERESSOURCE";
    const SCHEMA_VERSION: &'static str = "202607.1.0";
    const SCHEMA_SERIES: &'static str = "202607";
}
impl crate::bo4e_typed_sealed::Sealed for TechnischeRessource {}
impl Bo4eObject for TechnischeRessource {}
impl crate::bo4e_object_sealed::Sealed for TechnischeRessource {}
#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for TechnischeRessource {
    const EXPECTED_TYP: Option<&'static str> = Some(<Self as Bo4eTyped>::TYP_WIRE);
    fn stated_typ(&self) -> Option<&str> {
        self.typ.as_ref().map(|t| t.as_wire())
    }
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {
        source.read()
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for TechnischeRessource {}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensionData for TechnischeRessource {
    const SCHEMA_FIELDS: &'static [&'static str] = &[
        "_typ",
        "_version",
        "_id",
        "emobilitaetsart",
        "erzeugungsart",
        "istFernschaltbar",
        "istUnterbrechbar",
        "lokationsbuendelObjektcode",
        "lokationszuordnungen",
        "nennleistungabgabe",
        "nennleistungaufnahme",
        "speicherart",
        "speicherkapazitaet",
        "technischeRessourceId",
        "technischeRessourceNutzung",
        "technischeRessourceVerbrauchsart",
        "vorgelagerteMesslokationId",
        "waermenutzung",
        "zugeordneteMarktlokationId",
        "zugeordneteSteuerbareRessourceId",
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
impl std::fmt::Display for TechnischeRessource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json) => f.write_str(&json),
            Err(e) => write!(f, "<TechnischeRessource: serialization error: {e}>"),
        }
    }
}
impl crate::Bo4eStrict for TechnischeRessource {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<crate::strict::UnknownEnumValue>) {
        if let Some(typ) = self.typ.as_ref().filter(|t| **t != Self::TYP) {
            out.push(crate::strict::UnknownEnumValue::new(
                &crate::strict::field_path(path, "_typ"),
                typ.as_wire(),
            ));
        }
        if let Some(v) = &self.emobilitaetsart {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "emobilitaetsart"),
                out,
            );
        }
        if let Some(v) = &self.erzeugungsart {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "erzeugungsart"),
                out,
            );
        }
        if let Some(items) = &self.lokationszuordnungen {
            let child = crate::strict::field_path(path, "lokationszuordnungen");
            for (i, item) in items.iter().enumerate() {
                crate::Bo4eStrict::collect_unknown_enums(
                    &**item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
        if let Some(v) = &self.nennleistungabgabe {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "nennleistungabgabe"),
                out,
            );
        }
        if let Some(v) = &self.nennleistungaufnahme {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "nennleistungaufnahme"),
                out,
            );
        }
        if let Some(v) = &self.speicherart {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "speicherart"),
                out,
            );
        }
        if let Some(v) = &self.speicherkapazitaet {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "speicherkapazitaet"),
                out,
            );
        }
        if let Some(v) = &self.technische_ressource_nutzung {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "technischeRessourceNutzung"),
                out,
            );
        }
        if let Some(v) = &self.technische_ressource_verbrauchsart {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "technischeRessourceVerbrauchsart"),
                out,
            );
        }
        if let Some(v) = &self.waermenutzung {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "waermenutzung"),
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
impl crate::json::Bo4eExtensions for TechnischeRessource {
    fn collect_extension_paths(&self, path: &str, out: &mut Vec<String>) {
        for key in self._additional.keys() {
            out.push(crate::strict::extension_path(path, key));
        }
        if let Some(items) = &self.lokationszuordnungen {
            let child = crate::strict::field_path(path, "lokationszuordnungen");
            for (i, item) in items.iter().enumerate() {
                crate::json::Bo4eExtensions::collect_extension_paths(
                    &**item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
        if let Some(v) = &self.nennleistungabgabe {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "nennleistungabgabe"),
                out,
            );
        }
        if let Some(v) = &self.nennleistungaufnahme {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "nennleistungaufnahme"),
                out,
            );
        }
        if let Some(v) = &self.speicherkapazitaet {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "speicherkapazitaet"),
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
impl crate::zusatz_attribut::HasZusatzAttribute for TechnischeRessource {
    fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>> {
        self.zusatz_attribute.as_ref()
    }
    fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>> {
        &mut self.zusatz_attribute
    }
}
