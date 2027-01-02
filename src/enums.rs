//! The shared implementation behind every generated BO4E enum.

/// The wire text of an enum value this schema version does not define.
///
/// Held by the `Unknown` variant of every generated enum, so that a document
/// from a newer sender is written back as it was read. Only reading creates one:
/// deserialization, or `from_wire_lenient` on the enum.
///
/// ```
/// use rubo4e::current::Sparte;
///
/// let sparte = Sparte::from_wire_lenient("WASSERSTOFF");
/// assert!(sparte.is_unknown());
/// assert_eq!(sparte.as_wire(), "WASSERSTOFF");
/// ```
// Boxed twice so that an enum is two words and not three: documents hold many
// enums and next to no unknown values.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnknownValue(Box<Box<str>>);

impl UnknownValue {
    pub(crate) fn new(wire: &str) -> Self {
        Self(Box::new(wire.into()))
    }

    /// The value as the sender wrote it.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for UnknownValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.as_str(), f)
    }
}

impl std::fmt::Display for UnknownValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl AsRef<str> for UnknownValue {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Defines one BO4E enum from its variants, their wire values and the schema's
/// description.
macro_rules! bo4e_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident: $description:literal {
            $($(#[$variant_meta:meta])* $variant:ident = $wire:literal,)+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $($(#[$variant_meta])* $variant,)+
            /// A value this schema version does not define, kept as it was read.
            Unknown(crate::enums::UnknownValue),
        }

        impl $name {
            /// Every value the schema defines, in schema order.
            pub const VARIANTS: &'static [Self] = &[$(Self::$variant),+];

            /// The number of values the schema defines.
            pub const COUNT: usize = Self::VARIANTS.len();

            /// Iterates over every value the schema defines.
            pub fn iter_known() -> impl Iterator<Item = Self> + Clone {
                Self::VARIANTS.iter().cloned()
            }

            /// The wire text of this value.
            #[must_use]
            pub fn as_wire(&self) -> &str {
                match self {
                    $(Self::$variant => $wire,)+
                    Self::Unknown(value) => value.as_str(),
                }
            }

            /// Reads a wire value, refusing one the schema does not define.
            ///
            /// # Errors
            /// [`UnknownVariant`](crate::error::UnknownVariant), which carries the value.
            pub fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
                match s {
                    $($wire => Ok(Self::$variant),)+
                    other => Err(crate::error::UnknownVariant::new(other)),
                }
            }

            /// Reads a wire value, keeping one the schema does not define as
            /// `Unknown`. This is what deserialization does.
            #[must_use]
            pub fn from_wire_lenient(s: &str) -> Self {
                match s {
                    $($wire => Self::$variant,)+
                    other => Self::Unknown(crate::enums::UnknownValue::new(other)),
                }
            }

            /// Whether the schema does not define this value.
            #[must_use]
            pub const fn is_unknown(&self) -> bool {
                matches!(self, Self::Unknown(_))
            }

            /// Whether the schema defines this value.
            #[must_use]
            pub const fn is_known(&self) -> bool {
                !self.is_unknown()
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_wire())
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str {
                self.as_wire()
            }
        }

        /// Strict, like `from_wire`.
        impl std::str::FromStr for $name {
            type Err = crate::error::UnknownVariant;
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::from_wire(s)
            }
        }

        impl crate::bo4e_enum_sealed::Sealed for $name {}

        impl crate::Bo4eEnum for $name {
            const VARIANTS: &'static [Self] = Self::VARIANTS;
            const COUNT: usize = Self::COUNT;
            fn as_wire(&self) -> &str {
                Self::as_wire(self)
            }
            fn from_wire(s: &str) -> Result<Self, crate::error::UnknownVariant> {
                Self::from_wire(s)
            }
            fn from_wire_lenient(s: &str) -> Self {
                Self::from_wire_lenient(s)
            }
            fn is_unknown(&self) -> bool {
                Self::is_unknown(self)
            }
        }

        impl crate::Bo4eStrict for $name {
            fn collect_unknown_enums(
                &self,
                path: &crate::strict::Path<'_>,
                out: &mut Vec<crate::strict::UnknownEnumValue>,
            ) {
                if let Self::Unknown(value) = self {
                    out.push(crate::strict::UnknownEnumValue::new(path, value.as_str()));
                }
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.as_wire())
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
                struct Visitor;
                impl serde::de::Visitor<'_> for Visitor {
                    type Value = $name;
                    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        f.write_str(concat!("a ", stringify!($name), " value as a string"))
                    }
                    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<$name, E> {
                        Ok($name::from_wire_lenient(v))
                    }
                }
                d.deserialize_str(Visitor)
            }
        }

        #[cfg(feature = "schemars")]
        impl schemars::JsonSchema for $name {
            fn schema_name() -> std::borrow::Cow<'static, str> {
                stringify!($name).into()
            }
            fn schema_id() -> std::borrow::Cow<'static, str> {
                concat!(module_path!(), "::", stringify!($name)).into()
            }
            fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
                crate::schema_helpers::enum_schema($description, &[$($wire),+])
            }
        }

        #[cfg(feature = "utoipa")]
        impl utoipa::PartialSchema for $name {
            fn schema() -> utoipa::openapi::RefOr<utoipa::openapi::schema::Schema> {
                utoipa::openapi::ObjectBuilder::new()
                    .schema_type(utoipa::openapi::schema::Type::String)
                    .description((!$description.is_empty()).then_some($description))
                    .enum_values(Some([$($wire),+]))
                    .into()
            }
        }

        #[cfg(feature = "utoipa")]
        impl utoipa::ToSchema for $name {
            fn name() -> std::borrow::Cow<'static, str> {
                stringify!($name).into()
            }
        }

        #[cfg(test)]
        impl proptest::arbitrary::Arbitrary for $name {
            type Parameters = ();
            type Strategy = proptest::strategy::BoxedStrategy<Self>;
            fn arbitrary_with((): ()) -> Self::Strategy {
                use proptest::strategy::Strategy as _;
                proptest::sample::select(Self::VARIANTS).boxed()
            }
        }
    };
}
pub(crate) use bo4e_enum;
