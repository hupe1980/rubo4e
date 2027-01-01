//! JSON Schema of the types schemars cannot describe: dates and BO4E enums. The
//! generated code refers to it.

/// `Option<time::OffsetDateTime>`, which schemars 1.x does not know.
pub fn datetime_schema(_gen: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({ "type": ["string", "null"], "format": "date-time" })
}

/// `Option<time::Date>`.
pub fn date_schema(_gen: &mut schemars::SchemaGenerator) -> schemars::Schema {
    schemars::json_schema!({ "type": ["string", "null"], "format": "date" })
}

/// The JSON Schema of a BO4E enum: its description and the values it defines.
pub(crate) fn enum_schema(description: &str, values: &[&str]) -> schemars::Schema {
    let mut schema = schemars::json_schema!({ "type": "string", "enum": values });
    if !description.is_empty() {
        schema.insert("description".to_owned(), description.into());
    }
    schema
}
