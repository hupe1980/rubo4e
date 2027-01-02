//! Fields a document carries that the schema does not define.

use super::value;
use crate::strict::Path;
use serde_json::Value;

/// The most fields outside the schema that one struct may carry.
pub const MAX_EXTENSION_FIELDS: usize = 128;

/// The longest name of such a field, in bytes.
pub const MAX_EXTENSION_KEY_LEN: usize = 256;

/// The fields of one struct that the schema does not define, in the order they
/// arrived.
///
/// Every generated struct keeps them, so a document from a newer sender is
/// written back whole. Holds at most [`MAX_EXTENSION_FIELDS`] entries, and costs
/// one pointer when there are none.
///
/// Read it through [`Bo4eExtensionData::extension_data`] and write through
/// [`Bo4eExtensionData::set_extension`], which refuses names the schema defines.
///
/// Numbers are kept with the precision of a double. Producers who need more
/// write a string.
#[derive(Debug, Clone, Default)]
pub struct LimitedExtensionMap(Option<Box<indexmap::IndexMap<String, Value>>>);

impl LimitedExtensionMap {
    /// Inserts a field and returns the value the name held before. Replacing
    /// succeeds in a full map.
    fn try_insert(
        &mut self,
        key: String,
        value: Value,
    ) -> Result<Option<Value>, ExtensionInsertError> {
        if key.len() > MAX_EXTENSION_KEY_LEN {
            return Err(ExtensionInsertError::KeyTooLong { len: key.len() });
        }
        // Check capacity before allocating, so a rejected insert cannot leave an
        // empty map behind where there was none.
        if let Some(map) = self.0.as_deref() {
            if map.len() >= MAX_EXTENSION_FIELDS && !map.contains_key(&key) {
                return Err(ExtensionInsertError::Full);
            }
        }
        let map = self
            .0
            .get_or_insert_with(|| Box::new(indexmap::IndexMap::new()));
        Ok(map.insert(key, value))
    }

    /// Returns the value stored under `key`, if any.
    #[inline]
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.as_deref()?.get(key)
    }

    /// Returns the number of extension fields present.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.as_deref().map_or(0, indexmap::IndexMap::len)
    }

    /// Returns `true` when no extension fields are present.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.as_ref().is_none_or(|m| m.is_empty())
    }

    /// Whether a field of this name is present.
    #[must_use]
    pub fn contains_key(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    /// Iterates over the fields in the order they arrived.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.0
            .as_deref()
            .into_iter()
            .flatten()
            .map(|(k, v)| (k.as_str(), v))
    }

    /// Iterates over the field names in the order they arrived.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.iter().map(|(k, _)| k)
    }

    fn remove(&mut self, key: &str) -> Option<Value> {
        let map = self.0.as_deref_mut()?;
        let value = map.shift_remove(key);
        if map.is_empty() {
            self.0 = None;
        }
        value
    }
}

/// Why [`Bo4eExtensionData::set_extension`] refused a field.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ExtensionInsertError {
    /// The schema defines a field of this name. Set that field instead.
    #[error("`{key}` is a field of the schema, not an extension")]
    SchemaField {
        /// The refused name.
        key: String,
    },
    /// The key exceeds [`MAX_EXTENSION_KEY_LEN`].
    #[error(
        "extension key is {len} bytes, over the {} byte limit",
        MAX_EXTENSION_KEY_LEN
    )]
    KeyTooLong {
        /// Length of the offending key, in bytes.
        len: usize,
    },
    /// The map already holds [`MAX_EXTENSION_FIELDS`] entries and `key` is not
    /// one of them.
    #[error(
        "extension map already holds the maximum of {} fields",
        MAX_EXTENSION_FIELDS
    )]
    Full,
}

/// By content: an empty map equals one that was never filled.
impl PartialEq for LimitedExtensionMap {
    fn eq(&self, other: &Self) -> bool {
        match (self.0.as_deref(), other.0.as_deref()) {
            (Some(a), Some(b)) => a == b,
            (Some(m), None) | (None, Some(m)) => m.is_empty(),
            (None, None) => true,
        }
    }
}

impl serde::Serialize for LimitedExtensionMap {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap as _;
        match &self.0 {
            None => serializer.serialize_map(Some(0))?.end(),
            Some(map) => map.serialize(serializer),
        }
    }
}

impl<'de> serde::Deserialize<'de> for LimitedExtensionMap {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct LimitedVisitor;

        impl<'de> serde::de::Visitor<'de> for LimitedVisitor {
            type Value = LimitedExtensionMap;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(
                    f,
                    "a map with at most {MAX_EXTENSION_FIELDS} extension entries"
                )
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut access: A,
            ) -> Result<Self::Value, A::Error> {
                let mut map = indexmap::IndexMap::new();
                while let Some(key) = access.next_key::<String>()? {
                    if key.len() > MAX_EXTENSION_KEY_LEN {
                        return Err(serde::de::Error::custom(ExtensionInsertError::KeyTooLong {
                            len: key.len(),
                        }));
                    }
                    if map.len() >= MAX_EXTENSION_FIELDS {
                        return Err(serde::de::Error::custom(ExtensionInsertError::Full));
                    }
                    if map.contains_key(&key) {
                        return Err(value::duplicate(&key));
                    }
                    let item = access.next_value_seed(value::Strict)?;
                    map.insert(key, item);
                }
                Ok(LimitedExtensionMap(if map.is_empty() {
                    None
                } else {
                    Some(Box::new(map))
                }))
            }
        }

        deserializer.deserialize_map(LimitedVisitor)
    }
}

/// The fields of one struct that the schema does not define.
///
/// ```
/// use rubo4e::{current::Adresse, json::{Bo4eExtensionData, Bo4eJsonExt}};
///
/// let mut adresse = Adresse::from_json(r#"{"ort":"Köln","hausKennung":"A-1"}"#)?;
/// assert_eq!(adresse.extension_data().get("hausKennung").unwrap(), "A-1");
///
/// adresse.set_extension("etage", 3)?;
/// assert!(adresse.set_extension("ort", "Bonn").is_err());   // a schema field
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// This looks at one struct only. To ask about everything nested in it, use
/// [`Bo4eExtensions`].
///
/// Sealed: not implementable outside this crate.
pub trait Bo4eExtensionData: super::sealed::Sealed {
    /// The names of the fields the schema defines for this struct.
    const SCHEMA_FIELDS: &'static [&'static str];

    /// The fields this struct carries that the schema does not define.
    fn extension_data(&self) -> &LimitedExtensionMap;

    #[doc(hidden)]
    fn extension_data_mut(&mut self) -> &mut LimitedExtensionMap;

    /// Whether this struct carries any such field.
    fn has_extension_data(&self) -> bool {
        !self.extension_data().is_empty()
    }

    /// Sets a field the schema does not define, and returns its previous value.
    ///
    /// # Errors
    /// [`ExtensionInsertError`] if the schema defines the name, the name is too
    /// long, or the struct already carries [`MAX_EXTENSION_FIELDS`] others.
    fn set_extension(
        &mut self,
        key: impl Into<String>,
        value: impl Into<Value>,
    ) -> Result<Option<Value>, ExtensionInsertError> {
        let key = key.into();
        if Self::SCHEMA_FIELDS.contains(&key.as_str()) {
            return Err(ExtensionInsertError::SchemaField { key });
        }
        self.extension_data_mut().try_insert(key, value.into())
    }

    /// Removes such a field and returns its value.
    fn remove_extension(&mut self, key: &str) -> Option<Value> {
        self.extension_data_mut().remove(key)
    }
}

// ─── Recursive extension-data check ──────────────────────────────────────────

/// The fields a payload carried that this BO4E schema version does not define,
/// reported by [`Bo4eExtensions::ensure_no_extension_data`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownFieldError {
    /// JSON-paths of every field that landed in extension data.
    ///
    /// Dotted, with array indices in brackets, relative to the value that was
    /// checked — `kostenbloecke[0].kostenblockBEZEICHNUNG`. A key that is not a
    /// plain identifier is bracket-quoted; see
    /// [`Path::extension`].
    pub paths: Vec<String>,
}

impl std::fmt::Display for UnknownFieldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} field(s) are not defined by this BO4E schema version: ",
            self.paths.len()
        )?;
        crate::strict::write_some(f, &self.paths, |f, path| f.write_str(path))
    }
}

impl std::error::Error for UnknownFieldError {}

#[cfg(feature = "validate")]
impl From<UnknownFieldError> for garde::Error {
    fn from(e: UnknownFieldError) -> Self {
        garde::Error::new(e.to_string())
    }
}

/// Recursive check for fields BO4E does not define — anywhere in a decoded value.
///
/// Decoding accepts a misspelled field: it is kept as extension data, as a field
/// from a newer schema would be. This finds it.
///
/// ```
/// # #[cfg(all(feature = "json", feature = "versioned"))] {
/// use rubo4e::{current::Kosten, json::Bo4eExtensions};
///
/// let body = serde_json::json!({
///     "_typ": "KOSTEN",
///     "kostenbloecke": [{ "kostenblockBEZEICHNUNG": "x" }]   // misspelled
/// });
/// let kosten: Kosten = serde_json::from_value(body).unwrap();   // cannot fail
/// assert_eq!(kosten.kostenbloecke.as_ref().unwrap()[0].kostenblockbezeichnung, None);
///
/// assert_eq!(kosten.extension_paths(), ["kostenbloecke[0].kostenblockBEZEICHNUNG"]);
/// assert!(kosten.ensure_no_extension_data().is_err());
/// # }
/// ```
///
/// # Recursive, unlike [`Bo4eExtensionData`]
///
/// [`has_extension_data`](Bo4eExtensionData::has_extension_data) answers for one
/// struct, and above it answers `false` at the root because the stray key is a
/// level down. This descends through every nested BO, COM, `Option` and `Vec`,
/// reporting each finding at its JSON-path.
///
/// Only the top-level key of each extension entry counts: everything under it is
/// opaque by design, so `{"vendorX": {"a": 1, "b": 2}}` reports `vendorX`, once.
///
/// # The sibling of [`Bo4eStrict`](crate::Bo4eStrict)
///
/// | Question | Call |
/// |---|---|
/// | Does it use a **value** this schema version does not define? | [`ensure_known_enums`](crate::Bo4eStrict::ensure_known_enums) |
/// | Does it use a **field** this schema version does not define? | [`ensure_no_extension_data`](Bo4eExtensions::ensure_no_extension_data) |
///
/// Run this on documents you **produce**. On incoming ones it also refuses a sender
/// that is one schema release ahead.
///
/// # `AnyBo::Unknown` reports its `_typ`
///
/// A payload whose `_typ` matches no generated type has no field set to check
/// against. Rather than answer "clean" for a document it cannot read, the walk
/// reports `_typ` — read it as *"this was not checked"*.
///
/// # Order
///
/// A struct's own undefined keys first, then its children's, depth-first in field
/// order. Within one struct they follow `_additional`'s order: arrival order from
/// text, sorted from a [`Value`], whose objects are a `BTreeMap`.
///
/// # Not sealed
///
/// Like [`Bo4eStrict`](crate::Bo4eStrict): a downstream crate wrapping BO4E types
/// in its own can implement this so its wrappers join the same walk.
pub trait Bo4eExtensions {
    /// Appends, to `out`, the JSON-path of every extension field in `self`
    /// (recursively). `path` is where `self` sits in the document.
    ///
    /// The low-level primitive; prefer
    /// [`ensure_no_extension_data`](Bo4eExtensions::ensure_no_extension_data) or
    /// [`extension_paths`](Bo4eExtensions::extension_paths) unless you are
    /// composing the walk yourself.
    fn collect_extension_paths(&self, path: &Path<'_>, out: &mut Vec<String>);

    /// Returns the JSON-paths of every field, at any depth, that BO4E does not
    /// define. Empty when the value uses only schema fields.
    fn extension_paths(&self) -> Vec<String> {
        let mut out = Vec::new();
        self.collect_extension_paths(&Path::Root, &mut out);
        out
    }

    /// Returns `Err(`[`UnknownFieldError`]`)` listing every field BO4E does not
    /// define, or `Ok(())` when there are none.
    ///
    /// # Errors
    ///
    /// [`UnknownFieldError`], carrying one path per undefined field.
    fn ensure_no_extension_data(&self) -> Result<(), UnknownFieldError> {
        let paths = self.extension_paths();
        if paths.is_empty() {
            Ok(())
        } else {
            Err(UnknownFieldError { paths })
        }
    }
}

/// `schemars::JsonSchema` impl for [`LimitedExtensionMap`].
///
/// Delegates schema generation to `IndexMap<String, Value>`, which
/// produces `{"type":"object","additionalProperties":true}` — the correct
/// schema for an opaque extension-field bag.
#[cfg(feature = "schemars")]
impl schemars::JsonSchema for LimitedExtensionMap {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("LimitedExtensionMap")
    }

    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        <indexmap::IndexMap<String, Value>>::json_schema(generator)
    }
}

/// `utoipa::ToSchema` impl for [`LimitedExtensionMap`].
///
/// Represents the extension-field bag as an `object` with free additional
/// properties in the OpenAPI schema, mirroring the schemars implementation.
#[cfg(feature = "utoipa")]
impl utoipa::ToSchema for LimitedExtensionMap {
    fn name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("LimitedExtensionMap")
    }
}

#[cfg(feature = "utoipa")]
impl utoipa::PartialSchema for LimitedExtensionMap {
    fn schema() -> utoipa::openapi::RefOr<utoipa::openapi::schema::Schema> {
        utoipa::openapi::ObjectBuilder::new()
            .additional_properties(Some(
                utoipa::openapi::schema::AdditionalProperties::FreeForm(true),
            ))
            .into()
    }
}

/// `skip_serializing_if` helper for the [`LimitedExtensionMap`] extension field.
///
/// Returns `true` (skip) when the map contains no entries.
/// Used in the `#[serde(skip_serializing_if = …)]` attribute on `_additional`.
#[doc(hidden)]
#[inline]
pub fn ext_map_is_empty(m: &LimitedExtensionMap) -> bool {
    m.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_fresh_map_is_empty_and_allocates_nothing() {
        let ext = LimitedExtensionMap::default();
        assert!(ext.is_empty());
        assert_eq!(ext.len(), 0);
        assert_eq!(ext.get("anything"), None);
        assert_eq!(ext.iter().count(), 0);
        assert!(ext.0.is_none());
    }

    #[test]
    fn insert_returns_the_displaced_value_and_keeps_arrival_order() {
        let mut ext = LimitedExtensionMap::default();
        assert_eq!(ext.try_insert("b".into(), json!(1)), Ok(None));
        assert_eq!(ext.try_insert("a".into(), json!(2)), Ok(None));
        assert_eq!(ext.try_insert("b".into(), json!(3)), Ok(Some(json!(1))));

        assert_eq!(ext.len(), 2, "replacing must not grow the map");
        assert_eq!(ext.get("b"), Some(&json!(3)));
        assert_eq!(
            ext.keys().collect::<Vec<_>>(),
            ["b", "a"],
            "iteration follows insertion order, not sort order"
        );
    }

    #[test]
    fn an_oversized_key_is_refused_without_allocating() {
        let mut ext = LimitedExtensionMap::default();
        let key = "k".repeat(MAX_EXTENSION_KEY_LEN + 1);
        assert_eq!(
            ext.try_insert(key.clone(), json!(1)),
            Err(ExtensionInsertError::KeyTooLong { len: key.len() })
        );
        assert!(ext.is_empty());
        assert!(ext.0.is_none());
    }

    /// A key exactly at the limit is accepted; the cap is inclusive.
    #[test]
    fn a_key_at_the_limit_is_accepted() {
        let mut ext = LimitedExtensionMap::default();
        let key = "k".repeat(MAX_EXTENSION_KEY_LEN);
        assert_eq!(ext.try_insert(key, json!(1)), Ok(None));
        assert_eq!(ext.len(), 1);
    }

    /// At capacity, a *new* key is refused but an existing one can still be
    /// rewritten — otherwise a full map's contents would be frozen.
    #[test]
    fn a_full_map_refuses_new_keys_but_still_accepts_replacements() {
        let mut ext = LimitedExtensionMap::default();
        for i in 0..MAX_EXTENSION_FIELDS {
            assert_eq!(ext.try_insert(format!("k{i}"), json!(i)), Ok(None));
        }
        assert_eq!(ext.len(), MAX_EXTENSION_FIELDS);

        assert_eq!(
            ext.try_insert("one_too_many".into(), json!(0)),
            Err(ExtensionInsertError::Full)
        );
        assert_eq!(ext.len(), MAX_EXTENSION_FIELDS);

        assert_eq!(
            ext.try_insert("k0".into(), json!("new")),
            Ok(Some(json!(0)))
        );
        assert_eq!(ext.get("k0"), Some(&json!("new")));
    }

    /// Equality is by contents, so the unallocated and allocated-empty states
    /// cannot be told apart by `==`.
    #[test]
    fn emptiness_compares_equal_however_it_arose() {
        let unallocated = LimitedExtensionMap::default();

        let mut allocated = LimitedExtensionMap::default();
        assert_eq!(allocated.try_insert("x".into(), json!(1)), Ok(None));
        assert_ne!(allocated, unallocated);

        // Deserializing an empty object yields the unallocated state.
        let from_empty: LimitedExtensionMap = serde_json::from_str("{}").expect("valid");
        assert_eq!(from_empty, unallocated);
        assert!(from_empty.0.is_none());
    }

    #[test]
    fn deserialization_rejects_more_fields_than_the_hard_cap() {
        let body: String = (0..=MAX_EXTENSION_FIELDS)
            .map(|i| format!(r#""k{i}":{i}"#))
            .collect::<Vec<_>>()
            .join(",");
        let err = serde_json::from_str::<LimitedExtensionMap>(&format!("{{{body}}}"))
            .expect_err("over the hard cap");
        assert!(
            err.to_string().contains("maximum of 128 fields"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn deserialization_rejects_an_oversized_key() {
        let key = "k".repeat(MAX_EXTENSION_KEY_LEN + 1);
        let err = serde_json::from_str::<LimitedExtensionMap>(&format!(r#"{{"{key}":1}}"#))
            .expect_err("over the key-length cap");
        assert!(
            err.to_string().contains("over the 256 byte limit"),
            "unexpected error: {err}"
        );
    }
}
