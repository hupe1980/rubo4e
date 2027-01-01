//! Reading and writing BO4E documents as JSON.
//!
//! [`Bo4eJsonExt`] adds the methods to every generated struct and to
//! [`AnyBo`](crate::current::AnyBo):
//!
//! | You want to | Call |
//! |---|---|
//! | Read a document, from text or bytes | [`from_json`](Bo4eJsonExt::from_json) |
//! | Read with your own limits, or refuse what BO4E does not define | [`from_json_with`](Bo4eJsonExt::from_json_with) |
//! | Read a `serde_json::Value` you already hold | [`from_json_value`](Bo4eJsonExt::from_json_value) |
//! | Write a document | [`to_json`](Bo4eJsonExt::to_json) |
//! | Write it with sorted keys, to hash or sign it | [`to_json_canonical`](Bo4eJsonExt::to_json_canonical) |
//!
//! Plain `serde_json::from_str` works as well. It applies no limit beyond the
//! parser's own depth, does not compare `_typ`, and its errors name no field.

mod error;
pub(crate) mod extension;
mod read;
pub(crate) mod value;
mod write;

pub use error::{JsonError, JsonErrorKind};
#[doc(hidden)]
pub use extension::ext_map_is_empty;
pub use extension::{
    Bo4eExtensionData, Bo4eExtensions, ExtensionInsertError, LimitedExtensionMap,
    UnknownFieldError, MAX_EXTENSION_FIELDS, MAX_EXTENSION_KEY_LEN,
};
pub use read::JsonOptions;
pub(crate) use read::Source;

/// What the generated types tell the reader about themselves.
pub(crate) mod sealed {
    use super::{JsonError, Source};

    pub trait Sealed: Sized {
        /// The `_typ` the schema pins, if it pins one.
        #[doc(hidden)]
        const EXPECTED_TYP: Option<&'static str>;
        /// The `_typ` this value carries.
        #[doc(hidden)]
        fn stated_typ(&self) -> Option<&str>;
        #[doc(hidden)]
        fn decode(source: Source<'_>) -> Result<Self, JsonError>;
    }
}

/// JSON reading and writing for every generated struct and for
/// [`AnyBo`](crate::current::AnyBo).
///
/// Sealed: not implementable outside this crate.
pub trait Bo4eJsonExt:
    sealed::Sealed + serde::Serialize + serde::de::DeserializeOwned + crate::Bo4eStrict + Bo4eExtensions
{
    /// Reads a document from text or bytes, with the default [`JsonOptions`].
    ///
    /// Safe for input from outside: size, nesting and the number of objects are
    /// limited. Fields and enum values from a newer schema are kept and written
    /// back. A `_typ` that names another type is an error.
    ///
    /// ```
    /// use rubo4e::{current::Marktlokation, json::Bo4eJsonExt};
    ///
    /// let malo = Marktlokation::from_json(r#"{"marktlokationsId":"51238696781"}"#)?;
    /// assert!(malo.marktlokations_id.is_some());
    /// # Ok::<(), rubo4e::json::JsonError>(())
    /// ```
    ///
    /// # Errors
    /// [`JsonError`], which names the field.
    fn from_json(input: impl AsRef<[u8]>) -> Result<Self, JsonError> {
        Self::from_json_with(input, &JsonOptions::new())
    }

    /// Reads a document with your own limits and strictness.
    ///
    /// # Errors
    /// [`JsonError`], which names the field.
    fn from_json_with(input: impl AsRef<[u8]>, options: &JsonOptions) -> Result<Self, JsonError> {
        read::from_slice(input.as_ref(), options)
    }

    /// Reads an already parsed value, with the default limits.
    ///
    /// This does not check a document you built: a misspelled field name is kept
    /// as an extension field. Call
    /// [`ensure_no_extension_data`](Bo4eExtensions::ensure_no_extension_data) on
    /// the result, or build the value typed.
    ///
    /// # Errors
    /// [`JsonError`], which names the field.
    fn from_json_value(value: &serde_json::Value) -> Result<Self, JsonError> {
        read::from_value(value)
    }

    /// Writes the document: `_typ`, `_version` and `_id` first, then the other
    /// fields by name. Absent fields are left out.
    ///
    /// # Errors
    /// [`JsonError`] for a value without a JSON form, such as a timestamp after
    /// the year 9999.
    fn to_json(&self) -> Result<String, JsonError> {
        serde_json::to_string(self).map_err(|e| JsonError::write(&e))
    }

    /// Writes the document with the keys of every object sorted, so that equal
    /// documents give equal text. Use it to hash or sign a document.
    ///
    /// Keys are sorted and strings escaped as RFC 8785 asks for. BO4E amounts
    /// are strings, so its number format matters only for numbers in extension
    /// fields, which keep `serde_json`'s.
    ///
    /// # Errors
    /// As for [`to_json`](Self::to_json).
    fn to_json_canonical(&self) -> Result<String, JsonError> {
        write::canonical(self)
    }
}
