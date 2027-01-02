// @generated — do not edit by hand

use super::{Bo4eComponent, Bo4eTyped, ComTyp, Sigmoidparameter, ZusatzAttribut};
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(not(feature = "json"), derive(Eq, Hash))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "builder", derive(typed_builder::TypedBuilder))]
#[cfg_attr(feature = "validate", derive(garde::Validate))]
#[cfg_attr(feature = "validate", garde(allow_unvalidated))]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
#[cfg_attr(
    all(feature = "validate", feature = "versioned", feature = "decimal"),
    garde(custom(crate::validation::v202607::validate_preisstaffel_grenzen))
)]
/// Gibt die Staffelgrenzen der jeweiligen Preise an
///
/// > **Note:** [Preisstaffel JSON Schema](https://json-schema.app/view/%23?url=https://raw.githubusercontent.com/BO4E/BO4E-Schemas/v202607.1.0/src/bo4e_schemas/com/Preisstaffel.json)
pub struct Preisstaffel {
    /// BO4E type discriminant — always `ComTyp::Preisstaffel` for this struct.
    #[cfg_attr(feature = "serde", serde(rename = "_typ"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(
        feature = "builder",
        builder(default = Some(ComTyp::Preisstaffel), setter(skip))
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
    /// Standardisierte vom BDEW herausgegebene Liste, welche im Strommarkt die BDEW-Artikelnummer ablöst.
    #[cfg_attr(feature = "serde", serde(rename = "artikelId"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub artikel_id: Option<String>,
    /// Eine (beliebige) Bezeichnung für die Preisstaffel.
    #[cfg_attr(feature = "serde", serde(rename = "bezeichnung"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    pub bezeichnung: Option<String>,
    /// Preis pro abgerechneter Mengeneinheit. Die Mengeneinheit wird durch das übergeordnete Objekt angegeben.
    #[cfg_attr(feature = "serde", serde(rename = "preis"))]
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
    pub preis: Option<rust_decimal::Decimal>,
    /// Preis pro abgerechneter Mengeneinheit. Die Mengeneinheit wird durch das übergeordnete Objekt angegeben.
    #[cfg_attr(feature = "serde", serde(rename = "preis"))]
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
    pub preis: Option<String>,
    /// Parameter zur Berechnung des Preises anhand der Jahresmenge und weiterer netzbezogener Parameter
    #[cfg_attr(feature = "serde", serde(rename = "sigmoidparameter"))]
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    #[cfg_attr(feature = "builder", builder(default, setter(into)))]
    #[cfg_attr(feature = "validate", garde(dive))]
    pub sigmoidparameter: Option<Sigmoidparameter>,
    /// Exklusiver oberer Wert, bis zu dem die Staffel gilt (inklusiv).
    /// Grenzen werden bspw. wie folgt angegeben: `0 - 1000, 1001 - 2000, etc.`
    /// Werte zwischen den Grenzen (z.B. `1000,6`) rutschen in die obere Zone / Staffel.
    #[cfg_attr(feature = "serde", serde(rename = "staffelgrenzeBis"))]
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
    pub staffelgrenze_bis: Option<rust_decimal::Decimal>,
    /// Exklusiver oberer Wert, bis zu dem die Staffel gilt (inklusiv).
    /// Grenzen werden bspw. wie folgt angegeben: `0 - 1000, 1001 - 2000, etc.`
    /// Werte zwischen den Grenzen (z.B. `1000,6`) rutschen in die obere Zone / Staffel.
    #[cfg_attr(feature = "serde", serde(rename = "staffelgrenzeBis"))]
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
    pub staffelgrenze_bis: Option<String>,
    /// Inklusiver unterer Wert, ab dem die Staffel gilt (inklusiv).
    /// Grenzen werden bspw. wie folgt angegeben: `0 - 1000, 1001 - 2000, etc.`
    /// Werte zwischen den Grenzen (z.B. `1000,6`) rutschen in die obere Zone / Staffel.
    #[cfg_attr(feature = "serde", serde(rename = "staffelgrenzeVon"))]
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
    pub staffelgrenze_von: Option<rust_decimal::Decimal>,
    /// Inklusiver unterer Wert, ab dem die Staffel gilt (inklusiv).
    /// Grenzen werden bspw. wie folgt angegeben: `0 - 1000, 1001 - 2000, etc.`
    /// Werte zwischen den Grenzen (z.B. `1000,6`) rutschen in die obere Zone / Staffel.
    #[cfg_attr(feature = "serde", serde(rename = "staffelgrenzeVon"))]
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
    pub staffelgrenze_von: Option<String>,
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
impl Default for Preisstaffel {
    fn default() -> Self {
        Self {
            typ: Some(ComTyp::Preisstaffel),
            version: Some("202607.1.0".to_owned()),
            id: Default::default(),
            artikel_id: Default::default(),
            bezeichnung: Default::default(),
            preis: Default::default(),
            sigmoidparameter: Default::default(),
            staffelgrenze_bis: Default::default(),
            staffelgrenze_von: Default::default(),
            zusatz_attribute: Default::default(),
            _additional: Default::default(),
        }
    }
}
impl Bo4eTyped for Preisstaffel {
    type Typ = ComTyp;
    const TYP: ComTyp = ComTyp::Preisstaffel;
    const TYP_WIRE: &'static str = "PREISSTAFFEL";
    const SCHEMA_VERSION: &'static str = "202607.1.0";
    const SCHEMA_SERIES: &'static str = "202607";
}
impl crate::bo4e_typed_sealed::Sealed for Preisstaffel {}
impl Bo4eComponent for Preisstaffel {}
impl crate::bo4e_component_sealed::Sealed for Preisstaffel {}
#[cfg(feature = "json")]
impl crate::json::sealed::Sealed for Preisstaffel {
    const EXPECTED_TYP: Option<&'static str> = Some(<Self as Bo4eTyped>::TYP_WIRE);
    fn stated_typ(&self) -> Option<&str> {
        self.typ.as_ref().map(|t| t.as_wire())
    }
    fn decode(source: crate::json::Source<'_>) -> Result<Self, crate::json::JsonError> {
        source.read()
    }
}
#[cfg(feature = "json")]
impl crate::json::Bo4eJsonExt for Preisstaffel {}
#[cfg(feature = "json")]
impl crate::json::Bo4eExtensionData for Preisstaffel {
    const SCHEMA_FIELDS: &'static [&'static str] = &[
        "_typ",
        "_version",
        "_id",
        "artikelId",
        "bezeichnung",
        "preis",
        "sigmoidparameter",
        "staffelgrenzeBis",
        "staffelgrenzeVon",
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
impl std::fmt::Display for Preisstaffel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match serde_json::to_string(self) {
            Ok(json) => f.write_str(&json),
            Err(e) => write!(f, "<Preisstaffel: serialization error: {e}>"),
        }
    }
}
impl crate::Bo4eStrict for Preisstaffel {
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
        if let Some(v) = &self.sigmoidparameter {
            crate::Bo4eStrict::collect_unknown_enums(v, &path.field("sigmoidparameter"), out);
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
impl crate::json::Bo4eExtensions for Preisstaffel {
    fn collect_extension_paths(&self, path: &crate::strict::Path<'_>, out: &mut Vec<String>) {
        for key in self._additional.keys() {
            out.push(path.extension(key));
        }
        if let Some(v) = &self.sigmoidparameter {
            crate::json::Bo4eExtensions::collect_extension_paths(
                v,
                &path.field("sigmoidparameter"),
                out,
            );
        }
        if let Some(items) = &self.zusatz_attribute {
            let child = path.field("zusatzAttribute");
            for (i, item) in items.iter().enumerate() {
                crate::json::Bo4eExtensions::collect_extension_paths(item, &child.index(i), out);
            }
        }
    }
}
impl crate::zusatz_attribut::HasZusatzAttribute for Preisstaffel {
    fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>> {
        self.zusatz_attribute.as_ref()
    }
    fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>> {
        &mut self.zusatz_attribute
    }
}
