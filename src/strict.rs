//! Strict-decoding support for BO4E payloads.
//!
//! Reading keeps an enum value the schema does not define as `Unknown`, so that
//! a document from a newer sender survives. [`Bo4eStrict`](crate::Bo4eStrict)
//! finds every such value, for a boundary that has to refuse them:
//!
//! ```
//! # #[cfg(feature = "json")] {
//! use rubo4e::{current::Messlokation, json::Bo4eJsonExt, Bo4eStrict};
//!
//! let melo = Messlokation::from_json(r#"{"sparte":"PLASMA"}"#).unwrap();
//! let error = melo.ensure_known_enums().unwrap_err();
//! assert_eq!(error.paths(), ["sparte"]);
//! assert_eq!(error.found[0].value, "PLASMA");
//! # }
//! ```
//!
//! To refuse them while reading, set
//! [`JsonOptions::deny_unknown_values`](crate::json::JsonOptions::deny_unknown_values).

/// One value the schema does not define, and where it sits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownEnumValue {
    /// The field, for example `zaehler[0].zaehlertyp`. `_typ` for a document or
    /// component that states another type than the one it was read as.
    pub path: String,
    /// The value as the sender wrote it.
    pub value: String,
}

impl UnknownEnumValue {
    /// Records `value` at `path`.
    #[must_use]
    pub fn new(path: &str, value: &str) -> Self {
        Self {
            path: path.to_owned(),
            value: value.to_owned(),
        }
    }
}

/// The values of a document that the schema does not define, reported by
/// [`Bo4eStrict::ensure_known_enums`](crate::Bo4eStrict::ensure_known_enums).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrictError {
    /// Every such value, in field order.
    pub found: Vec<UnknownEnumValue>,
}

impl StrictError {
    /// The fields that hold them.
    #[must_use]
    pub fn paths(&self) -> Vec<&str> {
        self.found.iter().map(|f| f.path.as_str()).collect()
    }
}

impl std::fmt::Display for StrictError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} value(s) are not defined by this BO4E schema version: ",
            self.found.len()
        )?;
        for (i, found) in self.found.iter().enumerate() {
            let separator = if i == 0 { "" } else { ", " };
            write!(f, "{separator}{} = {:?}", found.path, found.value)?;
        }
        Ok(())
    }
}

impl std::error::Error for StrictError {}

#[cfg(feature = "validate")]
impl From<StrictError> for garde::Error {
    fn from(e: StrictError) -> Self {
        garde::Error::new(e.to_string())
    }
}

/// Joins a child field name onto a parent JSON-path.
///
/// Used by generated [`Bo4eStrict`](crate::Bo4eStrict) impls; rarely called
/// directly. The root path is the empty string, so the first segment carries no
/// leading dot.
#[inline]
pub fn field_path(parent: &str, field: &str) -> String {
    if parent.is_empty() {
        field.to_owned()
    } else {
        format!("{parent}.{field}")
    }
}

/// Joins an **extension** key onto a parent JSON-path.
///
/// Unlike [`field_path`], the key here comes off the wire rather than out of the
/// schema, so it can be any string up to
/// [`MAX_EXTENSION_KEY_LEN`](crate::json::MAX_EXTENSION_KEY_LEN) bytes — dots,
/// brackets and quotes included. A key of `"a.b"` rendered as `parent.a.b` would
/// read as two nested fields that do not exist, so anything that is not a plain
/// `[A-Za-z0-9_]` identifier is bracket-quoted instead:
///
/// ```
/// # #[cfg(all(feature = "versioned", feature = "json"))] {
/// use rubo4e::strict::extension_path;
///
/// assert_eq!(extension_path("", "meineId"), "meineId");
/// assert_eq!(extension_path("adresse", "meineId"), "adresse.meineId");
/// // Not an identifier — quoted, so the key stays one segment.
/// assert_eq!(extension_path("adresse", "a.b"), r#"adresse["a.b"]"#);
/// assert_eq!(extension_path("", "a.b"), r#"["a.b"]"#);
/// assert_eq!(extension_path("x", "he\"y"), r#"x["he\"y"]"#);
/// # }
/// ```
///
/// Used by generated [`Bo4eExtensions`](crate::json::Bo4eExtensions) impls.
#[cfg(feature = "json")]
#[cfg_attr(docsrs, doc(cfg(feature = "json")))]
pub fn extension_path(parent: &str, key: &str) -> String {
    let plain = !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if plain {
        return field_path(parent, key);
    }
    let mut out = String::with_capacity(parent.len() + key.len() + 4);
    out.push_str(parent);
    out.push_str("[\"");
    for c in key.chars() {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push_str("\"]");
    out
}

/// Joins an array index onto a parent JSON-path (`parent[i]`).
///
/// Used by generated [`Bo4eStrict`](crate::Bo4eStrict) impls; rarely called directly.
#[inline]
pub fn index_path(parent: &str, index: usize) -> String {
    format!("{parent}[{index}]")
}
