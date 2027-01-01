//! Reading free-form JSON without losing anything silently.
//!
//! `serde_json::Value` keeps the last of two equal keys. These readers refuse
//! the document instead, as generated structs do for their own fields.

use serde::de::{DeserializeSeed, Error, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use std::sync::LazyLock;

/// The key `serde_json` wraps a number in when its `arbitrary_precision`
/// feature is on. Any crate in the build can turn that feature on.
pub(crate) const NUMBER_KEY: &str = "$serde_json::private::Number";

/// Whether that feature is on: only then does the key mean a number.
pub(crate) static ARBITRARY_PRECISION: LazyLock<bool> = LazyLock::new(|| {
    const LONG: &str = "1.00000000000000000000000000001";
    LONG.parse::<Number>().is_ok_and(|n| n.to_string() == LONG)
});

/// Reads any JSON value, refusing a repeated key at any depth.
pub(super) struct Strict;

impl<'de> DeserializeSeed<'de> for Strict {
    type Value = Value;
    fn deserialize<D: serde::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Strict {
    type Value = Value;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("any JSON value")
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_some<D: serde::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(v.into())
    }
    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(v.into())
    }
    fn visit_f64<E>(self, v: f64) -> Result<Value, E> {
        Ok(v.into())
    }
    fn visit_str<E>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_owned()))
    }
    fn visit_string<E>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element_seed(Strict)? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Value, A::Error> {
        let mut map = Map::new();
        while let Some(key) = access.next_key::<String>()? {
            if key == NUMBER_KEY && map.is_empty() && *ARBITRARY_PRECISION {
                let digits: String = access.next_value()?;
                return digits.parse().map(Value::Number).map_err(A::Error::custom);
            }
            let value = access.next_value_seed(Strict)?;
            match map.entry(key) {
                serde_json::map::Entry::Vacant(slot) => {
                    slot.insert(value);
                }
                serde_json::map::Entry::Occupied(slot) => {
                    return Err(duplicate(slot.key()));
                }
            }
        }
        Ok(Value::Object(map))
    }
}

/// The error for a key stated twice, worded as serde words it for known fields.
pub(super) fn duplicate<E: Error>(key: &str) -> E {
    E::custom(format_args!("duplicate field `{key}`"))
}

/// Reads any JSON value, refusing a repeated key at any depth.
pub(crate) fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Value, D::Error> {
    d.deserialize_any(Strict)
}

/// [`deserialize`] for an optional field; `null` reads as absent.
pub(crate) fn deserialize_opt<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<Value>, D::Error> {
    Ok(match deserialize(d)? {
        Value::Null => None,
        value => Some(value),
    })
}
