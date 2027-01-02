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
    pub fn new(path: &Path<'_>, value: &str) -> Self {
        Self {
            path: path.to_string(),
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
        write_some(f, &self.found, |f, found| {
            write!(f, "{} = {:?}", found.path, found.value)
        })
    }
}

/// Writes the first 20 items: a document can hold any number of them.
pub(crate) fn write_some<T>(
    f: &mut std::fmt::Formatter<'_>,
    items: &[T],
    mut write: impl FnMut(&mut std::fmt::Formatter<'_>, &T) -> std::fmt::Result,
) -> std::fmt::Result {
    const SHOWN: usize = 20;
    for (i, item) in items.iter().take(SHOWN).enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        write(f, item)?;
    }
    match items.len().saturating_sub(SHOWN) {
        0 => Ok(()),
        more => write!(f, ", and {more} more"),
    }
}

impl std::error::Error for StrictError {}

#[cfg(feature = "validate")]
impl From<StrictError> for garde::Error {
    fn from(e: StrictError) -> Self {
        garde::Error::new(e.to_string())
    }
}

/// Where a walk over a document currently is.
///
/// Each step borrows the one before it, so walking costs no allocation. The text
/// is only written for a place where something was found.
///
/// ```
/// use rubo4e::strict::Path;
///
/// let root = Path::Root;
/// let list = root.field("zaehler");
/// assert_eq!(list.index(2).field("sparte").to_string(), "zaehler[2].sparte");
/// ```
#[derive(Debug, Clone, Copy)]
pub enum Path<'a> {
    /// The document itself, written as nothing.
    Root,
    /// A field the schema defines.
    Field(&'a Path<'a>, &'static str),
    /// An item of a list.
    Index(&'a Path<'a>, usize),
}

impl<'a> Path<'a> {
    /// The place of a field inside this one.
    #[must_use]
    pub const fn field(&'a self, name: &'static str) -> Self {
        Path::Field(self, name)
    }

    /// The place of a list item inside this one.
    #[must_use]
    pub const fn index(&'a self, index: usize) -> Self {
        Path::Index(self, index)
    }

    /// The text for a key that the schema does **not** define.
    ///
    /// The sender chose it, so it can hold dots, quotes or line breaks. Anything
    /// but letters, digits and `_` is put in quotes and escaped: it stays one
    /// step of the path and cannot start a new line in a log.
    ///
    /// ```
    /// use rubo4e::strict::Path;
    ///
    /// let adresse = Path::Root.field("adresse").extension("meineId");
    /// assert_eq!(adresse, "adresse.meineId");
    /// assert_eq!(Path::Root.extension("a.b"), r#"["a.b"]"#);
    /// assert_eq!(Path::Root.extension("a\nb"), r#"["a\nb"]"#);
    /// ```
    #[must_use]
    pub fn extension(&self, key: &str) -> String {
        let plain = !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
        match (self, plain) {
            (Path::Root, true) => key.to_owned(),
            (_, true) => format!("{self}.{key}"),
            (_, false) => format!("{self}[{key:?}]"),
        }
    }
}

impl std::fmt::Display for Path<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Path::Root => Ok(()),
            Path::Field(Path::Root, name) => f.write_str(name),
            Path::Field(parent, name) => write!(f, "{parent}.{name}"),
            Path::Index(parent, index) => write!(f, "{parent}[{index}]"),
        }
    }
}
