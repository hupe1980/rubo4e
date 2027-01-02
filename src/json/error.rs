use std::fmt;

/// Longest text taken over from a document or from a parser message.
const MAX_MESSAGE: usize = 240;

/// Why a document could not be read or written, and where.
///
/// ```
/// use rubo4e::{current::Rechnung, json::Bo4eJsonExt};
///
/// let text = r#"{"rechnungspositionen":[{"einzelpreis":{"wert":true}}]}"#;
/// let error = Rechnung::from_json(text).unwrap_err();
/// assert_eq!(error.path(), Some("rechnungspositionen[0].einzelpreis.wert"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    kind: JsonErrorKind,
    path: Option<String>,
    position: Option<(usize, usize)>,
}

/// What went wrong. See [`JsonError`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum JsonErrorKind {
    /// The input is not JSON.
    Syntax(String),
    /// The input is JSON, but a field does not hold what the schema asks for.
    Data(String),
    /// The input has more bytes than [`JsonOptions::max_bytes`](super::JsonOptions::max_bytes).
    TooLarge {
        /// The configured limit.
        limit: usize,
    },
    /// The input nests deeper than [`JsonOptions::max_depth`](super::JsonOptions::max_depth).
    TooDeep {
        /// The configured limit.
        limit: usize,
    },
    /// The input holds more objects and arrays than
    /// [`JsonOptions::max_containers`](super::JsonOptions::max_containers).
    TooManyContainers {
        /// The configured limit.
        limit: usize,
    },
    /// The objects and arrays of the input have more entries than
    /// [`JsonOptions::max_values`](super::JsonOptions::max_values).
    TooManyValues {
        /// The configured limit.
        limit: usize,
    },
    /// `_typ` names another type than the one asked for.
    WrongType {
        /// The type asked for.
        expected: &'static str,
        /// The type the document states.
        found: String,
    },
    /// [`AnyBo`](crate::current::AnyBo) was asked for, and the document states no `_typ`.
    MissingType,
    /// Fields the schema does not define, refused by
    /// [`JsonOptions::deny_unknown_fields`](super::JsonOptions::deny_unknown_fields).
    UnknownFields(crate::json::UnknownFieldError),
    /// Values the schema does not define, refused by
    /// [`JsonOptions::deny_unknown_values`](super::JsonOptions::deny_unknown_values).
    UnknownValues(crate::strict::StrictError),
    /// A value has no JSON form, for example a timestamp after the year 9999.
    Write(String),
}

impl JsonError {
    pub(super) fn new(kind: JsonErrorKind) -> Self {
        Self {
            kind,
            path: None,
            position: None,
        }
    }

    pub(super) fn write(e: &serde_json::Error) -> Self {
        Self::new(JsonErrorKind::Write(shorten(&e.to_string())))
    }

    pub(super) fn read(e: &serde_json::Error, path: Option<String>) -> Self {
        let mut message = e.to_string();
        let position = (e.line() > 0).then(|| (e.line(), e.column()));
        if let Some((line, column)) = position {
            let suffix = format!(" at line {line} column {column}");
            if let Some(rest) = message.strip_suffix(&suffix) {
                message.truncate(rest.len());
            }
        }
        let message = shorten(&message);
        Self {
            kind: if e.is_data() {
                JsonErrorKind::Data(message)
            } else {
                JsonErrorKind::Syntax(message)
            },
            path: path.filter(|p| p != "."),
            position,
        }
    }

    /// What went wrong.
    #[must_use]
    pub fn kind(&self) -> &JsonErrorKind {
        &self.kind
    }

    /// The field the error is about, for example
    /// `rechnungspositionen[1].einzelpreis.wert`. `None` for the document itself.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    /// The line the parser stopped at, counted from 1, when the input was text.
    #[must_use]
    pub fn line(&self) -> Option<usize> {
        self.position.map(|p| p.0)
    }

    /// The column the parser stopped at, when the input was text.
    #[must_use]
    pub fn column(&self) -> Option<usize> {
        self.position.map(|p| p.1)
    }
}

pub(super) fn shorten(text: &str) -> String {
    match text.char_indices().nth(MAX_MESSAGE) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(path) = &self.path {
            write!(f, "{path}: ")?;
        }
        match &self.kind {
            JsonErrorKind::Syntax(m) => write!(f, "not valid JSON: {m}")?,
            JsonErrorKind::Data(m) => f.write_str(m)?,
            JsonErrorKind::TooLarge { limit } => write!(f, "more than {limit} bytes")?,
            JsonErrorKind::TooDeep { limit } => write!(f, "nested deeper than {limit} levels")?,
            JsonErrorKind::TooManyContainers { limit } => {
                write!(f, "more than {limit} objects and arrays")?;
            }
            JsonErrorKind::TooManyValues { limit } => write!(f, "more than {limit} values")?,
            JsonErrorKind::WrongType { expected, found } => {
                write!(f, "expected `_typ` {expected}, found {found}")?;
            }
            JsonErrorKind::MissingType => f.write_str("the document states no `_typ`")?,
            JsonErrorKind::UnknownFields(e) => e.fmt(f)?,
            JsonErrorKind::UnknownValues(e) => e.fmt(f)?,
            JsonErrorKind::Write(m) => write!(f, "cannot be written as JSON: {m}")?,
        }
        if let Some((line, column)) = self.position {
            write!(f, " (line {line}, column {column})")?;
        }
        Ok(())
    }
}

impl std::error::Error for JsonError {}
