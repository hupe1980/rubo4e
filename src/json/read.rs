use super::error::{shorten, JsonError, JsonErrorKind};
use super::{sealed::Sealed, value, Bo4eJsonExt};
use serde::de::{DeserializeOwned, Error as _, IgnoredAny, MapAccess, Visitor};
use serde_json::Value;

/// Limits and strictness for [`Bo4eJsonExt::from_json_with`].
///
/// The default suits input from outside: every limit is on, and unknown fields
/// and values are kept rather than refused.
///
/// ```
/// use rubo4e::{current::Kosten, json::{Bo4eJsonExt, JsonOptions}};
///
/// let text = r#"{"_typ":"KOSTEN","kostenbloecke":[{"kostenblockBEZEICHNUNG":"x"}]}"#;
/// assert!(Kosten::from_json(text).is_ok());
///
/// let closed = JsonOptions::new().deny_unknown_fields(true);
/// assert!(Kosten::from_json_with(text, &closed).is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct JsonOptions {
    max_bytes: usize,
    max_depth: usize,
    max_containers: usize,
    max_values: usize,
    deny_unknown_fields: bool,
    deny_unknown_values: bool,
}

/// The most levels `serde_json` reads.
const PARSER_DEPTH: usize = 127;

impl JsonOptions {
    /// 16 MiB, 64 levels, 100 000 objects and arrays, 1 000 000 values.
    ///
    /// A year of quarter-hours needs about 70 000 objects with 300 000 values.
    pub const fn new() -> Self {
        Self {
            max_bytes: 16 * 1024 * 1024,
            max_depth: 64,
            max_containers: 100_000,
            max_values: 1_000_000,
            deny_unknown_fields: false,
            deny_unknown_values: false,
        }
    }

    /// The largest input, in bytes. Not applied to an already parsed value.
    pub const fn max_bytes(mut self, limit: usize) -> Self {
        self.max_bytes = limit;
        self
    }

    /// The deepest nesting. Values above 127 have no effect.
    ///
    /// Each level takes stack while reading, in a debug build several times as
    /// much as in a release build.
    pub const fn max_depth(mut self, limit: usize) -> Self {
        self.max_depth = if limit < PARSER_DEPTH {
            limit
        } else {
            PARSER_DEPTH
        };
        self
    }

    /// The most objects and arrays in one document.
    ///
    /// `{}` is two bytes on the wire and a whole struct once read, so this limit
    /// and [`max_values`](Self::max_values) bound the memory, not the size.
    pub const fn max_containers(mut self, limit: usize) -> Self {
        self.max_containers = limit;
        self
    }

    /// The most entries of all objects and arrays together. An empty one counts
    /// as one.
    pub const fn max_values(mut self, limit: usize) -> Self {
        self.max_values = limit;
        self
    }

    /// Whether to refuse a field the schema does not define, at any depth.
    pub const fn deny_unknown_fields(mut self, deny: bool) -> Self {
        self.deny_unknown_fields = deny;
        self
    }

    /// Whether to refuse an enum value or `_typ` the schema does not define, at
    /// any depth.
    pub const fn deny_unknown_values(mut self, deny: bool) -> Self {
        self.deny_unknown_values = deny;
        self
    }

    fn check_text(&self, text: &str) -> Result<(), JsonError> {
        let (mut depth, mut containers, mut commas) = (0usize, 0usize, 0usize);
        let mut bytes = text.bytes();
        while let Some(byte) = bytes.next() {
            match byte {
                b'"' => loop {
                    match bytes.next() {
                        Some(b'\\') => {
                            bytes.next();
                        }
                        Some(b'"') | None => break,
                        Some(_) => {}
                    }
                },
                b'{' | b'[' => {
                    depth += 1;
                    containers += 1;
                    self.check_counts(depth, containers, containers + commas)?;
                }
                b',' => {
                    commas += 1;
                    self.check_counts(depth, containers, containers + commas)?;
                }
                b'}' | b']' => depth = depth.saturating_sub(1),
                _ => {}
            }
        }
        Ok(())
    }

    fn check_value(
        &self,
        value: &Value,
        depth: usize,
        (containers, values): (&mut usize, &mut usize),
    ) -> Result<(), JsonError> {
        let entries = match value {
            Value::Array(items) => items.len(),
            Value::Object(map) => map.len(),
            _ => return Ok(()),
        };
        *containers += 1;
        *values += entries.max(1);
        self.check_counts(depth, *containers, *values)?;
        match value {
            Value::Array(items) => items
                .iter()
                .try_for_each(|v| self.check_value(v, depth + 1, (containers, values))),
            Value::Object(map) => map
                .values()
                .try_for_each(|v| self.check_value(v, depth + 1, (containers, values))),
            _ => Ok(()),
        }
    }

    #[inline]
    fn check_counts(
        &self,
        depth: usize,
        containers: usize,
        values: usize,
    ) -> Result<(), JsonError> {
        if depth > self.max_depth {
            return Err(JsonError::new(JsonErrorKind::TooDeep {
                limit: self.max_depth,
            }));
        }
        if containers > self.max_containers {
            return Err(JsonError::new(JsonErrorKind::TooManyContainers {
                limit: self.max_containers,
            }));
        }
        if values > self.max_values {
            return Err(JsonError::new(JsonErrorKind::TooManyValues {
                limit: self.max_values,
            }));
        }
        Ok(())
    }
}

impl Default for JsonOptions {
    fn default() -> Self {
        Self::new()
    }
}

pub(super) fn from_slice<T: Bo4eJsonExt>(
    input: &[u8],
    options: &JsonOptions,
) -> Result<T, JsonError> {
    if input.len() > options.max_bytes {
        return Err(JsonError::new(JsonErrorKind::TooLarge {
            limit: options.max_bytes,
        }));
    }
    let text = std::str::from_utf8(input)
        .map_err(|e| JsonError::new(JsonErrorKind::Syntax(e.to_string())))?;
    // Some .NET writers put a byte order mark in front.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    options.check_text(text)?;
    finish(T::decode(Source::Text(text))?, options)
}

pub(super) fn from_value<T: Bo4eJsonExt>(value: &Value) -> Result<T, JsonError> {
    let options = JsonOptions::new();
    options.check_value(value, 1, (&mut 0, &mut 0))?;
    finish(T::decode(Source::Value(value))?, &options)
}

fn finish<T: Bo4eJsonExt>(value: T, options: &JsonOptions) -> Result<T, JsonError> {
    if options.deny_unknown_fields {
        value
            .ensure_no_extension_data()
            .map_err(|e| JsonError::new(JsonErrorKind::UnknownFields(e)))?;
    }
    if options.deny_unknown_values {
        value
            .ensure_known_enums()
            .map_err(|e| JsonError::new(JsonErrorKind::UnknownValues(e)))?;
    }
    Ok(value)
}

/// A document to decode, as text or as an already parsed value.
#[derive(Clone, Copy)]
pub enum Source<'a> {
    Text(&'a str),
    Value(&'a Value),
}

impl Source<'_> {
    /// Decodes one generated struct and compares its `_typ`.
    pub(crate) fn read<T: Sealed + DeserializeOwned>(self) -> Result<T, JsonError> {
        let mismatch = |found: Option<&str>| match (T::EXPECTED_TYP, found) {
            (Some(expected), Some(found)) if expected != found => {
                Err(JsonError::new(JsonErrorKind::WrongType {
                    expected,
                    found: shorten(found),
                }))
            }
            _ => Ok(()),
        };
        // Tracking the path costs time, so it waits for a failure.
        let fast = match self {
            Self::Text(text) => serde_json::from_str::<T>(text),
            Self::Value(value) => T::deserialize(value),
        };
        let error = match fast {
            Ok(value) => {
                mismatch(value.stated_typ())?;
                return Ok(value);
            }
            Err(e) => e,
        };
        // A document of another type fails on some field first. Say the type.
        if let Ok(Some(found)) = self.peek_typ() {
            mismatch(Some(&found))?;
        }
        let tracked = match self {
            Self::Text(text) => {
                let d = &mut serde_json::Deserializer::from_str(text);
                serde_path_to_error::deserialize::<_, T>(d)
            }
            Self::Value(value) => serde_path_to_error::deserialize::<_, T>(value),
        };
        Err(match tracked {
            Err(e) => JsonError::read(e.inner(), Some(e.path().to_string())),
            // Text after the document: only the full parse sees it.
            Ok(_) => JsonError::read(&error, None),
        })
    }

    /// Decodes a document no generated type matches.
    pub(crate) fn read_any(self) -> Result<Value, JsonError> {
        match self {
            Self::Text(text) => {
                let d = &mut serde_json::Deserializer::from_str(text);
                value::deserialize(&mut *d)
                    .and_then(|v| d.end().map(|()| v))
                    .map_err(|e| JsonError::read(&e, None))
            }
            Self::Value(value) => Ok(value.clone()),
        }
    }

    /// The `_typ` the document states, which has to be present.
    pub(crate) fn typ(self) -> Result<String, JsonError> {
        self.peek_typ()
            .map_err(|e| JsonError::read(&e, None))?
            .ok_or_else(|| JsonError::new(JsonErrorKind::MissingType))
    }

    fn peek_typ(self) -> Result<Option<String>, serde_json::Error> {
        let mut found = None;
        let visitor = TypVisitor(&mut found);
        let result = match self {
            Self::Text(text) => {
                use serde::Deserializer as _;
                serde_json::Deserializer::from_str(text).deserialize_map(visitor)
            }
            Self::Value(value) => serde::Deserializer::deserialize_map(value, visitor),
        };
        match (found, result) {
            (Some(typ), _) => Ok(Some(typ)),
            (None, Ok(())) => Ok(None),
            (None, Err(e)) => Err(e),
        }
    }
}

/// Finds `_typ` and stops there: writers put it first.
struct TypVisitor<'a>(&'a mut Option<String>);

impl<'de> Visitor<'de> for TypVisitor<'_> {
    type Value = ();

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a BO4E object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<(), A::Error> {
        while let Some(key) = map.next_key::<std::borrow::Cow<'_, str>>()? {
            if key == "_typ" {
                *self.0 = map.next_value::<Option<String>>()?;
                return match self.0 {
                    Some(_) => Err(A::Error::custom("found")),
                    None => continue_to_end(map),
                };
            }
            map.next_value::<IgnoredAny>()?;
        }
        Ok(())
    }
}

fn continue_to_end<'de, A: MapAccess<'de>>(mut map: A) -> Result<(), A::Error> {
    while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
    Ok(())
}
