// @generated — do not edit by hand

use super::{
    Bilanzierungsmethode, Bo4eObject, Bo4eTyped, BoTyp, Dienstleistungstyp, Geraet,
    Marktteilnehmer, Preisposition, Preisstatus, Sparte, Zeitraum, ZusatzAttribut,
};
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(feature = "json"), derive(Eq, Hash))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "builder", derive(typed_builder::TypedBuilder))]
#[cfg_attr(feature = "validate", derive(garde::Validate))]
#[cfg_attr(feature = "validate", garde(allow_unvalidated))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
/// Variante des Preisblattmodells zur Abbildung der Preise für wahlfreie Dienstleistungen
///
/// > **Note:** [PreisblattDienstleistung JSON Schema](https://json-schema.app/view/%23?url=https://raw.githubusercontent.com/BO4E/BO4E-Schemas/v202607.1.0/src/bo4e_schemas/bo/PreisblattDienstleistung.json)
pub struct PreisblattDienstleistung {
    /// BO4E type discriminant — always `BoTyp::PreisblattDienstleistung` for this struct.
    #[cfg_attr(feature = "serde", serde(rename = "_typ"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(
        feature = "builder",
        builder(default = Some(BoTyp::PreisblattDienstleistung), setter(skip))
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
    /// Dienstleistung, für die der Preis abgebildet wird, z.B. Sperrung/Entsperrung
    #[cfg_attr(feature = "serde", serde(rename = "basisdienstleistung"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub basisdienstleistung: Option<Dienstleistungstyp>,
    /// Eine Bezeichnung für das Preisblatt
    #[cfg_attr(feature = "serde", serde(rename = "bezeichnung"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub bezeichnung: Option<String>,
    /// Die Preise gelten für Marktlokationen der angebebenen Bilanzierungsmethode
    #[cfg_attr(feature = "serde", serde(rename = "bilanzierungsmethode"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub bilanzierungsmethode: Option<Bilanzierungsmethode>,
    /// Hier kann der Preis auf bestimmte Geräte eingegrenzt werden. Z.B. auf die Zählergröße
    #[cfg_attr(feature = "serde", serde(rename = "geraetedetails"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub geraetedetails: Option<Box<Geraet>>,
    /// Der Zeitraum für den der Preis festgelegt ist
    #[cfg_attr(feature = "serde", serde(rename = "gueltigkeit"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub gueltigkeit: Option<Zeitraum>,
    /// Der Netzbetreiber, der die Preise veröffentlicht hat
    #[cfg_attr(feature = "serde", serde(rename = "herausgeber"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub herausgeber: Option<Box<Marktteilnehmer>>,
    /// Weitere Dienstleistungen, die im Preis enthalten sind
    #[cfg_attr(feature = "serde", serde(rename = "inklusiveDienstleistungen"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub inklusive_dienstleistungen: Option<Vec<Dienstleistungstyp>>,
    /// Die einzelnen Positionen, die mit dem Preisblatt abgerechnet werden können. Z.B. Arbeitspreis, Grundpreis etc
    #[cfg_attr(feature = "serde", serde(rename = "preispositionen"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub preispositionen: Option<Vec<Preisposition>>,
    /// Merkmal, das anzeigt, ob es sich um vorläufige oder endgültige Preise handelt
    #[cfg_attr(feature = "serde", serde(rename = "preisstatus"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub preisstatus: Option<Preisstatus>,
    /// Preisblatt gilt für angegebene Sparte
    #[cfg_attr(feature = "serde", serde(rename = "sparte"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub sparte: Option<Sparte>,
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
impl Default for PreisblattDienstleistung {
    fn default() -> Self {
        Self {
            typ: Some(BoTyp::PreisblattDienstleistung),
            version: Some("202607.1.0".to_owned()),
            id: Default::default(),
            basisdienstleistung: Default::default(),
            bezeichnung: Default::default(),
            bilanzierungsmethode: Default::default(),
            geraetedetails: Default::default(),
            gueltigkeit: Default::default(),
            herausgeber: Default::default(),
            inklusive_dienstleistungen: Default::default(),
            preispositionen: Default::default(),
            preisstatus: Default::default(),
            sparte: Default::default(),
            zusatz_attribute: Default::default(),
            _additional: Default::default(),
        }
    }
}
impl Bo4eTyped for PreisblattDienstleistung {
    type Typ = BoTyp;
    const TYP: BoTyp = BoTyp::PreisblattDienstleistung;
    const TYP_WIRE: &'static str = "PREISBLATTDIENSTLEISTUNG";
    const SCHEMA_VERSION: &'static str = "202607.1.0";
    const SCHEMA_SERIES: &'static str = "202607";
}
impl crate::bo4e_typed_sealed::Sealed for PreisblattDienstleistung {}
impl Bo4eObject for PreisblattDienstleistung {}
impl crate::bo4e_object_sealed::Sealed for PreisblattDienstleistung {}
#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for PreisblattDienstleistung {
    const EXPECTED_TYP: Option<&'static str> = Some(<Self as Bo4eTyped>::TYP_WIRE);
    fn stated_typ(&self) -> Option<&str> {
        self.typ.as_ref().map(|t| t.as_wire())
    }
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {
        source.read()
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for PreisblattDienstleistung {}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensionData for PreisblattDienstleistung {
    const SCHEMA_FIELDS: &'static [&'static str] = &[
        "_typ",
        "_version",
        "_id",
        "basisdienstleistung",
        "bezeichnung",
        "bilanzierungsmethode",
        "geraetedetails",
        "gueltigkeit",
        "herausgeber",
        "inklusiveDienstleistungen",
        "preispositionen",
        "preisstatus",
        "sparte",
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
impl std::fmt::Display for PreisblattDienstleistung {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json) => f.write_str(&json),
            Err(e) => write!(f, "<PreisblattDienstleistung: serialization error: {e}>"),
        }
    }
}
impl crate::Bo4eStrict for PreisblattDienstleistung {
    fn collect_unknown_enums(&self, path: &str, out: &mut Vec<crate::strict::UnknownEnumValue>) {
        if let Some(typ) = self.typ.as_ref().filter(|t| **t != Self::TYP) {
            out.push(crate::strict::UnknownEnumValue::new(
                &crate::strict::field_path(path, "_typ"),
                typ.as_wire(),
            ));
        }
        if let Some(v) = &self.basisdienstleistung {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "basisdienstleistung"),
                out,
            );
        }
        if let Some(v) = &self.bilanzierungsmethode {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "bilanzierungsmethode"),
                out,
            );
        }
        if let Some(v) = &self.geraetedetails {
            crate::Bo4eStrict::collect_unknown_enums(
                &**v,
                &crate::strict::field_path(path, "geraetedetails"),
                out,
            );
        }
        if let Some(v) = &self.gueltigkeit {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "gueltigkeit"),
                out,
            );
        }
        if let Some(v) = &self.herausgeber {
            crate::Bo4eStrict::collect_unknown_enums(
                &**v,
                &crate::strict::field_path(path, "herausgeber"),
                out,
            );
        }
        if let Some(items) = &self.inklusive_dienstleistungen {
            let child = crate::strict::field_path(path, "inklusiveDienstleistungen");
            for (i, item) in items.iter().enumerate() {
                crate::Bo4eStrict::collect_unknown_enums(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
        if let Some(items) = &self.preispositionen {
            let child = crate::strict::field_path(path, "preispositionen");
            for (i, item) in items.iter().enumerate() {
                crate::Bo4eStrict::collect_unknown_enums(
                    item,
                    &crate::strict::index_path(&child, i),
                    out,
                );
            }
        }
        if let Some(v) = &self.preisstatus {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "preisstatus"),
                out,
            );
        }
        if let Some(v) = &self.sparte {
            crate::Bo4eStrict::collect_unknown_enums(
                v,
                &crate::strict::field_path(path, "sparte"),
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
impl crate::json::Bo4eExtensions for PreisblattDienstleistung {
    fn collect_extension_paths(&self, path: &str, out: &mut Vec<String>) {
        for key in self._additional.keys() {
            out.push(crate::strict::extension_path(path, key));
        }
        if let Some(v) = &self.geraetedetails {
            crate::json::Bo4eExtensions::collect_extension_paths(
                &**v,
                &crate::strict::field_path(path, "geraetedetails"),
                out,
            );
        }
        if let Some(v) = &self.gueltigkeit {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &crate::strict::field_path(path, "gueltigkeit"),
                out,
            );
        }
        if let Some(v) = &self.herausgeber {
            crate::json::Bo4eExtensions::collect_extension_paths(
                &**v,
                &crate::strict::field_path(path, "herausgeber"),
                out,
            );
        }
        if let Some(items) = &self.preispositionen {
            let child = crate::strict::field_path(path, "preispositionen");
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
impl crate::zusatz_attribut::HasZusatzAttribute for PreisblattDienstleistung {
    fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>> {
        self.zusatz_attribute.as_ref()
    }
    fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>> {
        &mut self.zusatz_attribute
    }
}
