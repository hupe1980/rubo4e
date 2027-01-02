//! Namespaced `ZusatzAttribut`s: the supported way to carry what BO4E does not
//! model.
//!
//! BO4E gives every BO and COM a `zusatzAttribute` list, and does not say how two
//! systems writing into it stay apart. This module adds a `namespace:key`
//! convention and typed accessors.
//!
//! ```
//! # #[cfg(all(feature = "versioned", feature = "json"))] {
//! use rubo4e::current::SteuerbareRessource;
//! use rubo4e::zusatz_attribut::{Namespace, ZusatzAttributeExt};
//!
//! // Declared once, in the crate that owns the namespace.
//! const HEMS: Namespace = Namespace::from_static("hems");
//!
//! let mut sr = SteuerbareRessource::default();
//!
//! // BO4E has no slot for an EEBUS SKI, so it travels in a namespace.
//! sr.set_zusatz_attribut(HEMS.name("eebus-ski"),
//!     "d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0",
//! );
//!
//! assert_eq!(
//!     sr.zusatz_attribut_str(&HEMS.name("eebus-ski")),
//!     Some("d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0"),
//! );
//!
//! // The wire form is the flat BO4E name, so any BO4E reader still sees it.
//! let names: Vec<&str> = sr.zusatz_attribute().filter_map(|a| a.name.as_deref()).collect();
//! assert_eq!(names, ["hems:eebus-ski"]);
//! # }
//! ```
//!
//! # Limits
//!
//! - A receiver may drop `zusatzAttribute`, so do not make it the only copy of a
//!   value.
//! - Without a namespace, `"id"` written by two systems is one entry, and the
//!   second write wins.
//! - Where BO4E has a field, use it: a control channel's characteristic is
//!   [`SteuerkanalLeistungsbeschreibung`].
//!
//! [`set_zusatz_attribut_as`](ZusatzAttributeExt::set_zusatz_attribut_as) stores any
//! `Serialize`, such as a code list of your own.
//!
//! [`SteuerkanalLeistungsbeschreibung`]: crate::current::SteuerkanalLeistungsbeschreibung

use std::borrow::Cow;
use std::marker::PhantomData;

use crate::current::ZusatzAttribut;

/// The character that separates a namespace from a key.
pub const SEPARATOR: char = ':';

// ─── Namespaces ──────────────────────────────────────────────────────────────

/// Why a namespace prefix was rejected.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum NamespaceError {
    /// The prefix was empty.
    #[error("a namespace prefix may not be empty")]
    Empty,
    /// The prefix contained the separator, which would make the split ambiguous.
    #[error("a namespace prefix may not contain the separator ':'")]
    ContainsSeparator,
    /// The prefix contained a character outside `[A-Za-z0-9_-]`.
    #[error("invalid character '{character}' at position {position}; a namespace prefix is [A-Za-z0-9_-]+")]
    InvalidCharacter {
        /// Byte offset of the offending character.
        position: usize,
        /// The character itself.
        character: char,
    },
}

/// A reserved prefix for `ZusatzAttribut` names — the `mako` in `"mako:vorgangsnummer"`.
///
/// Two systems writing into the same `zusatzAttribute` list collide on any name
/// they both choose. A namespace makes that impossible by construction, and makes
/// "everything this system wrote" a query rather than a guess.
///
/// Each system declares its own, usually as a `const` with
/// [`Namespace::from_static`]; runtime strings go through [`Namespace::new`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Namespace(Cow<'static, str>);

impl Namespace {
    /// Creates a namespace, validating the prefix.
    ///
    /// # Errors
    /// [`NamespaceError`] if the prefix is empty, contains the separator, or
    /// carries a character outside `[A-Za-z0-9_-]`.
    ///
    /// # Examples
    /// ```
    /// # #[cfg(feature = "versioned")] {
    /// use rubo4e::zusatz_attribut::Namespace;
    ///
    /// assert!(Namespace::new("acme-billing").is_ok());
    /// assert!(Namespace::new("acme:billing").is_err());
    /// # }
    /// ```
    pub fn new(prefix: &str) -> Result<Self, NamespaceError> {
        Self::check(prefix)?;
        Ok(Self(Cow::Owned(prefix.to_owned())))
    }

    /// Creates a namespace from a `'static` literal, in `const` context.
    ///
    /// Validates the same way as [`new`](Self::new), but at compile time when
    /// used in a `const`, so an application declares its namespaces once:
    ///
    /// ```
    /// # #[cfg(feature = "versioned")] {
    /// use rubo4e::zusatz_attribut::Namespace;
    ///
    /// const HEMS: Namespace = Namespace::from_static("hems");
    /// assert_eq!(HEMS.as_str(), "hems");
    /// # }
    /// ```
    ///
    /// # Panics
    /// If the literal is not a valid prefix (empty, contains the separator, or a
    /// character outside `[A-Za-z0-9_-]`). In a `const` that is a compile error.
    /// For strings that arrive at run time, use [`new`](Self::new).
    #[must_use]
    pub const fn from_static(prefix: &'static str) -> Self {
        let bytes = prefix.as_bytes();
        assert!(!bytes.is_empty(), "namespace prefix is empty");
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            assert!(
                b.is_ascii_alphanumeric() || b == b'_' || b == b'-',
                "namespace prefix may contain only [A-Za-z0-9_-]"
            );
            i += 1;
        }
        Self(Cow::Borrowed(prefix))
    }

    fn check(prefix: &str) -> Result<(), NamespaceError> {
        if prefix.is_empty() {
            return Err(NamespaceError::Empty);
        }
        for (position, character) in prefix.char_indices() {
            if character == SEPARATOR {
                return Err(NamespaceError::ContainsSeparator);
            }
            if !character.is_ascii_alphanumeric() && character != '_' && character != '-' {
                return Err(NamespaceError::InvalidCharacter {
                    position,
                    character,
                });
            }
        }
        Ok(())
    }

    /// The prefix, without the separator.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The full `ZusatzAttribut` name for `key` — `"hems"` + `"eebus-ski"` →
    /// `"hems:eebus-ski"`.
    #[must_use]
    pub fn name(&self, key: &str) -> String {
        let mut out = String::with_capacity(self.0.len() + 1 + key.len());
        out.push_str(&self.0);
        out.push(SEPARATOR);
        out.push_str(key);
        out
    }

    /// Splits a `ZusatzAttribut` name into its namespace prefix and key.
    ///
    /// Splits at the **first** separator, so a key may itself contain one.
    /// Returns `None` for a name with no separator — a plain, un-namespaced
    /// attribute — and for one whose prefix is empty, since `""` is not a prefix
    /// [`new`](Self::new) would ever hand out.
    ///
    /// ```
    /// # #[cfg(feature = "versioned")] {
    /// use rubo4e::zusatz_attribut::Namespace;
    ///
    /// assert_eq!(Namespace::split("hems:eebus-ski"), Some(("hems", "eebus-ski")));
    /// assert_eq!(Namespace::split("mako:ref:1"), Some(("mako", "ref:1")));
    /// assert_eq!(Namespace::split("kundennummer"), None);
    /// assert_eq!(Namespace::split(":orphan"), None);
    /// # }
    /// ```
    #[must_use]
    pub fn split(name: &str) -> Option<(&str, &str)> {
        let (prefix, key) = name.split_once(SEPARATOR)?;
        (!prefix.is_empty()).then_some((prefix, key))
    }

    /// The key part of `name`, if it is in this namespace.
    #[must_use]
    pub fn key_of<'a>(&self, name: &'a str) -> Option<&'a str> {
        let (ns, key) = Self::split(name)?;
        (ns == self.0).then_some(key)
    }
}

impl std::fmt::Display for Namespace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{SEPARATOR}", self.0)
    }
}

impl std::str::FromStr for Namespace {
    type Err = NamespaceError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Accept both `"hems"` and the `"hems:"` spelling `Display` writes.
        Self::new(s.strip_suffix(SEPARATOR).unwrap_or(s))
    }
}

// ─── Typed keys ──────────────────────────────────────────────────────────────

/// A namespaced attribute name that also fixes the **type** of its value.
///
/// A [`Namespace`] stops two systems colliding on a name. It does not stop them
/// disagreeing about what the value behind that name *is* — one writing a string
/// where the other reads an object. An `AttributKey<T>` closes that too: the key
/// and the type travel together, as one `const` both sides import.
///
/// ```
/// # #[cfg(all(feature = "versioned", feature = "json"))] {
/// use rubo4e::current::Marktlokation;
/// use rubo4e::zusatz_attribut::{AttributKey, Namespace, ZusatzAttributeExt};
///
/// # #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
/// # struct Ladepunkt { evse_id: String }
/// // Declared once, in the crate that owns the namespace.
/// const HEMS: Namespace = Namespace::from_static("hems");
/// const LADEPUNKT: AttributKey<Ladepunkt> = AttributKey::new(HEMS, "ladepunkt");
///
/// let mut malo = Marktlokation::default();
/// malo.set_zusatz_attribut_key(&LADEPUNKT, &Ladepunkt { evse_id: "DE*ABC*E123".into() }).unwrap();
///
/// assert_eq!(LADEPUNKT.name(), "hems:ladepunkt");
/// let read = malo.zusatz_attribut_key(&LADEPUNKT).unwrap().unwrap();
/// assert_eq!(read.evse_id, "DE*ABC*E123");
/// # }
/// ```
pub struct AttributKey<T: ?Sized> {
    namespace: Namespace,
    key: &'static str,
    // `fn() -> T` rather than `T`, so the key is `Send + Sync` and carries no
    // drop or variance obligation from the value type it names.
    _value: PhantomData<fn() -> T>,
}

impl<T: ?Sized> AttributKey<T> {
    /// Declares a key. `const`, so a registry is a list of `const`s.
    ///
    /// `key` may contain the [`SEPARATOR`]: a name is split at the first one.
    #[must_use]
    pub const fn new(namespace: Namespace, key: &'static str) -> Self {
        Self {
            namespace,
            key,
            _value: PhantomData,
        }
    }

    /// The namespace this key lives in.
    #[must_use]
    pub const fn namespace(&self) -> &Namespace {
        &self.namespace
    }

    /// The key, without its namespace.
    #[must_use]
    pub const fn key(&self) -> &'static str {
        self.key
    }

    /// The full `ZusatzAttribut` name — `"mabis:zaehlpunkt"`.
    #[must_use]
    pub fn name(&self) -> String {
        self.namespace.name(self.key)
    }
}

// Written out, because `derive` would ask the same of `T`, which is only a marker.
impl<T: ?Sized> Clone for AttributKey<T> {
    fn clone(&self) -> Self {
        Self::new(self.namespace.clone(), self.key)
    }
}

impl<T: ?Sized> PartialEq for AttributKey<T> {
    fn eq(&self, other: &Self) -> bool {
        (&self.namespace, self.key) == (&other.namespace, other.key)
    }
}

impl<T: ?Sized> Eq for AttributKey<T> {}

impl<T: ?Sized> std::hash::Hash for AttributKey<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (&self.namespace, self.key).hash(state);
    }
}

impl<T: ?Sized> std::fmt::Debug for AttributKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AttributKey({:?})", self.name())
    }
}

impl<T: ?Sized> std::fmt::Display for AttributKey<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{SEPARATOR}{}", self.namespace.as_str(), self.key)
    }
}

/// The keys `rubo4e` itself registers, so two crates carrying the same MaBiS fact
/// carry it under the same name.
///
/// A key here is a commitment: its name and its type are part of the crate's
/// public API and change only with a major version. The bar for adding one is
/// therefore the bar the crate applies to every hand-written accessor — the value must
/// **qualify a BO4E field** that cannot express the distinction on its own.
/// A domain aggregate of some other standard does not qualify, however useful:
/// it belongs in the crate that owns that standard, which can register its own
/// key in its own namespace with [`AttributKey::new`].
///
/// ```
/// # #[cfg(all(feature = "versioned", feature = "json"))] {
/// use rubo4e::current::Messlokation;
/// use rubo4e::identifiers::{Zaehlpunkt, Zaehlpunktart, Zaehlpunktbezeichnung};
/// use rubo4e::zusatz_attribut::{well_known, ZusatzAttributeExt};
///
/// // A Zählpunkt (eMob) is *not* a Messlokations-ID, so it cannot go in
/// // `messlokationsId` — it goes here, under the key both sides import.
/// let mut melo = Messlokation::default();
/// melo.set_zusatz_attribut_key(
///     &well_known::ZAEHLPUNKT,
///     &Zaehlpunkt::new(
///         Zaehlpunktart::NetzgangzeitreiheEmob,
///         Zaehlpunktbezeichnung::new("DE0000000000000000000000000000042").unwrap(),
///     ),
/// )
/// .unwrap();
///
/// assert_eq!(well_known::ZAEHLPUNKT.name(), "mabis:zaehlpunkt");
/// let zp = melo.zusatz_attribut_key(&well_known::ZAEHLPUNKT).unwrap().unwrap();
/// assert!(zp.is_emobilitaet());
/// # }
/// ```
pub mod well_known {
    use super::{AttributKey, Namespace};

    /// Which kind of Zählpunkt a Zählpunktbezeichnung names.
    ///
    /// BO4E has one field for a Zählpunktbezeichnung and assumes it is always a
    /// Messlokation; BK6-20-160 § 1.6.2 says the Zählpunkt (eMob) explicitly is
    /// not. See [`crate::identifiers::Zaehlpunkt`].
    pub const ZAEHLPUNKT: AttributKey<crate::identifiers::Zaehlpunkt> =
        AttributKey::new(Namespace::from_static("mabis"), "zaehlpunkt");
}

// ─── The generated half ──────────────────────────────────────────────────────

/// Access to a type's `zusatzAttribute` field.
///
/// Implemented by the generator for every BO4E Geschäftsobjekt and component that
/// declares one — which is all of them but [`ZusatzAttribut`] itself. You do not
/// implement this; you use [`ZusatzAttributeExt`], which is blanket-implemented
/// on top of it.
pub trait HasZusatzAttribute {
    /// The field, as the schema declares it.
    fn zusatz_attribute_field(&self) -> Option<&Vec<ZusatzAttribut>>;

    /// The field, mutably — `None` included, so a first write can create the
    /// vector.
    fn zusatz_attribute_field_mut(&mut self) -> &mut Option<Vec<ZusatzAttribut>>;
}

// ─── The ergonomic half ──────────────────────────────────────────────────────

/// Reading and writing `zusatzAttribute`, with and without a namespace.
///
/// Blanket-implemented for every type that implements [`HasZusatzAttribute`], so
/// it is available on every BO4E Geschäftsobjekt and component.
///
/// # Ordering and duplicates
///
/// Entries keep their order. A document can carry a name twice;
/// [`zusatz_attribut`] reads the first. Setting or removing a name acts on every
/// entry that has it, so an older value cannot come back.
///
/// [`zusatz_attribut`]: ZusatzAttributeExt::zusatz_attribut
pub trait ZusatzAttributeExt: HasZusatzAttribute {
    /// Every attribute, in order.
    fn zusatz_attribute(&self) -> impl Iterator<Item = &ZusatzAttribut> {
        self.zusatz_attribute_field()
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
    }

    /// The first attribute with this exact name.
    fn zusatz_attribut(&self, name: &str) -> Option<&ZusatzAttribut> {
        self.zusatz_attribute()
            .find(|a| a.name.as_deref() == Some(name))
    }

    /// Every attribute inside `namespace`, as `(key, attribute)`.
    ///
    /// Attributes with no name, or a name in another namespace, are skipped.
    fn zusatz_attribute_in<'a>(
        &'a self,
        namespace: &'a Namespace,
    ) -> impl Iterator<Item = (&'a str, &'a ZusatzAttribut)> {
        self.zusatz_attribute()
            .filter_map(move |a| Some((namespace.key_of(a.name.as_deref()?)?, a)))
    }

    /// The value of the first attribute with this name, as a string.
    ///
    /// With the `json` feature the value is a `serde_json::Value`, and this reads
    /// only a JSON string — a number or an object yields `None`. Use
    /// [`zusatz_attribut_as`](Self::zusatz_attribut_as) for those.
    fn zusatz_attribut_str(&self, name: &str) -> Option<&str> {
        let attribut = self.zusatz_attribut(name)?;
        #[cfg(feature = "json")]
        {
            attribut.wert.as_ref()?.as_str()
        }
        #[cfg(not(feature = "json"))]
        {
            attribut.wert.as_deref()
        }
    }

    /// Sets an attribute to a string value.
    ///
    /// Returns the value it had, as an entry, if it had one.
    fn set_zusatz_attribut(
        &mut self,
        name: impl Into<String>,
        wert: impl Into<String>,
    ) -> Option<ZusatzAttribut> {
        let name = name.into();
        #[cfg(feature = "json")]
        let wert = serde_json::Value::String(wert.into());
        #[cfg(not(feature = "json"))]
        let wert = wert.into();
        self.put_zusatz_attribut(ZusatzAttribut {
            name: Some(name),
            wert: Some(wert),
            ..Default::default()
        })
    }

    /// Puts `attribut` in the place of the first entry with its name and drops any
    /// later one, or appends it. Returns the first.
    ///
    /// The `set_*` methods are built on this. An attribute without a `name` is
    /// always appended.
    fn put_zusatz_attribut(&mut self, attribut: ZusatzAttribut) -> Option<ZusatzAttribut> {
        let slot = self
            .zusatz_attribute_field_mut()
            .get_or_insert_with(Vec::new);
        let first = slot
            .iter()
            .position(|a| a.name.is_some() && a.name == attribut.name);
        let Some(first) = first else {
            slot.push(attribut);
            return None;
        };
        let mut index = 0;
        slot.retain(|a| {
            index += 1;
            index <= first + 1 || a.name != attribut.name
        });
        Some(std::mem::replace(&mut slot[first], attribut))
    }

    /// Removes every attribute with this name and returns the first.
    ///
    /// The field is `None` once its last entry is removed. Without a match
    /// nothing changes.
    fn remove_zusatz_attribut(&mut self, name: &str) -> Option<ZusatzAttribut> {
        take(self.zusatz_attribute_field_mut(), |n| n == name)
            .into_iter()
            .next()
    }

    /// Removes every attribute in `namespace` and returns them, in order.
    ///
    /// The call to make before handing a document to a partner who has no business
    /// seeing one system's internals.
    fn remove_zusatz_attribute_in(&mut self, namespace: &Namespace) -> Vec<ZusatzAttribut> {
        take(self.zusatz_attribute_field_mut(), |n| {
            namespace.key_of(n).is_some()
        })
    }

    /// Reads an attribute's value as `T`.
    ///
    /// `None` when the attribute is absent or carries no value;
    /// `Some(Err(_))` when it is present but does not deserialize into `T`.
    ///
    /// ```
    /// # #[cfg(all(feature = "versioned", feature = "json"))] {
    /// use rubo4e::current::TechnischeRessource;
    /// use rubo4e::zusatz_attribut::{Namespace, ZusatzAttributeExt};
    ///
    /// // A code list BO4E does not publish stays a type in *your* crate.
    /// const HEMS: Namespace = Namespace::from_static("hems");
    /// #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    /// #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
    /// enum Steuerungsvariante { Direktansteuerung, Ems }
    ///
    /// let mut tr = TechnischeRessource::default();
    /// tr.set_zusatz_attribut_as(
    ///     HEMS.name("steuerungsvariante"),
    ///     &Steuerungsvariante::Ems,
    /// ).unwrap();
    ///
    /// let read: Steuerungsvariante = tr
    ///     .zusatz_attribut_as(&HEMS.name("steuerungsvariante"))
    ///     .unwrap()
    ///     .unwrap();
    /// assert_eq!(read, Steuerungsvariante::Ems);
    /// # }
    /// ```
    #[cfg(feature = "json")]
    #[cfg_attr(docsrs, doc(cfg(feature = "json")))]
    fn zusatz_attribut_as<T: serde::de::DeserializeOwned>(
        &self,
        name: &str,
    ) -> Option<Result<T, serde_json::Error>> {
        let wert = self.zusatz_attribut(name)?.wert.as_ref()?;
        Some(T::deserialize(wert))
    }

    /// Sets an attribute to the JSON encoding of `value`.
    ///
    /// # Errors
    /// [`serde_json::Error`] if `value` does not serialize.
    #[cfg(feature = "json")]
    #[cfg_attr(docsrs, doc(cfg(feature = "json")))]
    fn set_zusatz_attribut_as<T: serde::Serialize + ?Sized>(
        &mut self,
        name: impl Into<String>,
        value: &T,
    ) -> Result<Option<ZusatzAttribut>, serde_json::Error> {
        let wert = serde_json::to_value(value)?;
        Ok(self.put_zusatz_attribut(ZusatzAttribut {
            name: Some(name.into()),
            wert: Some(wert),
            ..Default::default()
        }))
    }

    /// Reads the value behind a typed key.
    ///
    /// `None` when the attribute is absent or carries no value; `Some(Err(_))`
    /// when it is present but is not the type the key declares.
    #[cfg(feature = "json")]
    #[cfg_attr(docsrs, doc(cfg(feature = "json")))]
    fn zusatz_attribut_key<T: serde::de::DeserializeOwned>(
        &self,
        key: &AttributKey<T>,
    ) -> Option<Result<T, serde_json::Error>> {
        let wert = self
            .zusatz_attribute_in(&key.namespace)
            .find(|(k, _)| *k == key.key)?
            .1
            .wert
            .as_ref()?;
        Some(T::deserialize(wert))
    }

    /// Writes the value behind a typed key, replacing any existing entry.
    ///
    /// # Errors
    /// [`serde_json::Error`] if `value` does not serialize.
    #[cfg(feature = "json")]
    #[cfg_attr(docsrs, doc(cfg(feature = "json")))]
    fn set_zusatz_attribut_key<T: serde::Serialize>(
        &mut self,
        key: &AttributKey<T>,
        value: &T,
    ) -> Result<Option<ZusatzAttribut>, serde_json::Error> {
        self.set_zusatz_attribut_as(key.name(), value)
    }
}

impl<T: HasZusatzAttribute + ?Sized> ZusatzAttributeExt for T {}

/// Moves out the attributes whose name matches, in order.
fn take(
    field: &mut Option<Vec<ZusatzAttribut>>,
    matches: impl Fn(&str) -> bool,
) -> Vec<ZusatzAttribut> {
    let matches = |a: &ZusatzAttribut| a.name.as_deref().is_some_and(&matches);
    // An empty list stays one: a caller who removed nothing changed nothing.
    if !field.iter().flatten().any(matches) {
        return Vec::new();
    }
    let (taken, kept): (Vec<_>, Vec<_>) = field.take().into_iter().flatten().partition(matches);
    *field = Some(kept).filter(|k| !k.is_empty());
    taken
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEMS: Namespace = Namespace::from_static("hems");
    const MAKO: Namespace = Namespace::from_static("mako");

    #[test]
    fn from_static_accepts_what_new_accepts() {
        assert_eq!(HEMS, Namespace::new("hems").unwrap());
        assert_eq!(
            Namespace::from_static("acme-billing_2").as_str(),
            "acme-billing_2"
        );
    }

    #[test]
    #[should_panic(expected = "namespace prefix may contain only")]
    fn from_static_rejects_the_separator() {
        let _ = Namespace::from_static("a:b");
    }

    #[test]
    #[should_panic(expected = "namespace prefix is empty")]
    fn from_static_rejects_empty() {
        let _ = Namespace::from_static("");
    }
    use crate::current::{Marktlokation, SteuerbareRessource};

    #[test]
    fn namespace_rejects_what_would_be_ambiguous() {
        assert_eq!(Namespace::new(""), Err(NamespaceError::Empty));
        assert_eq!(
            Namespace::new("a:b"),
            Err(NamespaceError::ContainsSeparator)
        );
        assert!(matches!(
            Namespace::new("a b"),
            Err(NamespaceError::InvalidCharacter { position: 1, .. })
        ));
        assert!(Namespace::new("acme-billing_2").is_ok());
    }

    /// Every key the crate defines must be well formed, or `Namespace::split`
    /// reads part of the key as a namespace.
    #[test]
    fn well_known_keys_are_well_formed() {
        fn check(name: &str, ns: &Namespace, key: &str) {
            assert!(!key.is_empty(), "{name}: empty key");
            assert!(
                !key.contains(SEPARATOR),
                "{name}: key contains the separator"
            );
            assert_eq!(Namespace::split(name), Some((ns.as_str(), key)));
        }
        check(
            &well_known::ZAEHLPUNKT.name(),
            well_known::ZAEHLPUNKT.namespace(),
            well_known::ZAEHLPUNKT.key(),
        );
    }

    #[test]
    fn display_and_from_str_round_trip() {
        let ns = HEMS;
        assert_eq!(ns.to_string(), "hems:");
        assert_eq!("hems:".parse::<Namespace>().unwrap(), ns);
        assert_eq!("hems".parse::<Namespace>().unwrap(), ns);
    }

    #[test]
    fn split_takes_the_first_separator_only() {
        assert_eq!(Namespace::split("mako:ref:1"), Some(("mako", "ref:1")));
        // An empty prefix is not a namespace — `new` would never hand one out.
        assert_eq!(Namespace::split(":orphan"), None);
        assert_eq!(HEMS.key_of("hems:a:b"), Some("a:b"));
        assert_eq!(HEMS.key_of("mako:a"), None);
        assert_eq!(HEMS.key_of("plain"), None);
    }

    #[test]
    fn set_replaces_rather_than_appends() {
        let mut sr = SteuerbareRessource::default();
        assert!(sr.set_zusatz_attribut(HEMS.name("ski"), "aaa").is_none());
        let old = sr
            .set_zusatz_attribut(HEMS.name("ski"), "bbb")
            .expect("the first value comes back");
        assert_eq!(old.name.as_deref(), Some("hems:ski"));
        assert_eq!(sr.zusatz_attribute().count(), 1);
        assert_eq!(sr.zusatz_attribut_str(&HEMS.name("ski")), Some("bbb"));
    }

    #[test]
    fn namespaces_do_not_collide() {
        let mut malo = Marktlokation::default();
        malo.set_zusatz_attribut(MAKO.name("id"), "M-1");
        malo.set_zusatz_attribut(HEMS.name("id"), "H-1");
        assert_eq!(malo.zusatz_attribute().count(), 2);
        assert_eq!(malo.zusatz_attribut_str(&MAKO.name("id")), Some("M-1"));
        assert_eq!(malo.zusatz_attribut_str(&HEMS.name("id")), Some("H-1"));
    }

    #[test]
    fn removing_a_namespace_leaves_the_others() {
        let mut malo = Marktlokation::default();
        malo.set_zusatz_attribut(MAKO.name("a"), "1");
        malo.set_zusatz_attribut("kundennummer", "K-9");
        malo.set_zusatz_attribut(MAKO.name("b"), "2");

        let taken = malo.remove_zusatz_attribute_in(&MAKO);
        assert_eq!(taken.len(), 2);
        assert_eq!(malo.zusatz_attribute().count(), 1);
        assert_eq!(malo.zusatz_attribut_str("kundennummer"), Some("K-9"));
    }

    /// Otherwise an older value comes back from the dead.
    #[test]
    fn removing_a_name_removes_every_attribute_of_that_name() {
        let named = |wert: &str| {
            let mut one = Marktlokation::default();
            one.set_zusatz_attribut("id", wert);
            one.zusatz_attribute.unwrap().remove(0)
        };
        let mut malo = Marktlokation {
            zusatz_attribute: Some(vec![named("new"), named("old")]),
            ..Default::default()
        };
        assert_eq!(malo.remove_zusatz_attribut("id"), Some(named("new")));
        assert_eq!(malo.zusatz_attribute, None);
    }

    #[test]
    fn remove_on_an_absent_list_is_a_no_op() {
        let mut malo = Marktlokation::default();
        assert!(malo.remove_zusatz_attribut("nope").is_none());
        assert!(malo.remove_zusatz_attribute_in(&HEMS).is_empty());
        assert!(malo.zusatz_attribute_field().is_none());

        malo.zusatz_attribute = Some(Vec::new());
        assert!(malo.remove_zusatz_attribut("nope").is_none());
        assert_eq!(malo.zusatz_attribute, Some(Vec::new()));
    }

    #[test]
    fn setting_a_name_replaces_every_attribute_of_that_name() {
        let mut malo = Marktlokation::default();
        for (name, wert) in [("id", "a"), ("x", "y"), ("id", "b")] {
            malo.zusatz_attribute
                .get_or_insert_with(Vec::new)
                .push(ZusatzAttribut {
                    name: Some(name.into()),
                    wert: Some(wert.into()),
                    ..Default::default()
                });
        }
        let old = malo.set_zusatz_attribut("id", "new").unwrap();
        assert_eq!(old.wert, Some("a".into()));
        let names: Vec<_> = malo
            .zusatz_attribute()
            .map(|a| a.name.as_deref().unwrap())
            .collect();
        assert_eq!(names, ["id", "x"]);
        assert_eq!(malo.zusatz_attribut_str("id"), Some("new"));
    }

    /// The value type is a marker and owes the key nothing.
    #[test]
    fn a_key_is_clone_whatever_its_value_is() {
        struct Opaque;
        let key = AttributKey::<Opaque>::new(HEMS, "k");
        assert_eq!(key.clone(), key);
        assert_eq!(format!("{key:?}"), r#"AttributKey("hems:k")"#);
    }

    /// A nameless entry is never treated as "the same" as another nameless one.
    #[test]
    fn nameless_attributes_are_appended() {
        let mut malo = Marktlokation::default();
        malo.put_zusatz_attribut(ZusatzAttribut::default());
        malo.put_zusatz_attribut(ZusatzAttribut::default());
        assert_eq!(malo.zusatz_attribute().count(), 2);
    }

    #[cfg(feature = "json")]
    #[test]
    fn typed_values_round_trip() {
        #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
        struct Steuerung {
            variante: String,
            stufen: u8,
        }

        let mut sr = SteuerbareRessource::default();
        sr.set_zusatz_attribut_as(
            HEMS.name("steuerung"),
            &Steuerung {
                variante: "EMS".into(),
                stufen: 4,
            },
        )
        .unwrap();

        let read: Steuerung = sr
            .zusatz_attribut_as(&HEMS.name("steuerung"))
            .unwrap()
            .unwrap();
        assert_eq!(read.stufen, 4);

        // A structured value is not a string, and does not pretend to be one.
        assert_eq!(sr.zusatz_attribut_str(&HEMS.name("steuerung")), None);

        // A type mismatch is an error, not a silent `None`.
        assert!(sr
            .zusatz_attribut_as::<u8>(&HEMS.name("steuerung"))
            .unwrap()
            .is_err());
    }
}
