//! `FromStr` on generated enums: always available, and strict.
//!
//! `str::parse` accepts exactly the wire values a schema version defines, the
//! same as `from_wire`, and rejects everything else, including `"UNKNOWN"`, the
//! catch-all's own spelling. Lenient reading stays with `Deserialize`.
//!
//! ```text
//! cargo test --test enum_from_str --no-default-features --features versioned
//! ```

#![cfg(feature = "versioned")]

use std::path::PathBuf;
use std::str::FromStr;

use rubo4e::current::{BoTyp, ComTyp, Mengeneinheit, Sparte};
use rubo4e::error::UnknownVariant;
use rubo4e::Bo4eEnum;

/// Every known value parses to itself; `"UNKNOWN"` and an undefined string do not.
fn parses_strictly<E>()
where
    E: Bo4eEnum + FromStr<Err = UnknownVariant> + PartialEq + std::fmt::Debug,
{
    for variant in E::VARIANTS {
        assert_eq!(variant.as_wire().parse::<E>().as_ref(), Ok(variant));
    }
    assert_eq!(
        "UNKNOWN".parse::<E>(),
        Err(UnknownVariant::new("UNKNOWN")),
        "the catch-all's spelling is not a value"
    );
    assert_eq!(
        "NOT_A_REAL_VALUE".parse::<E>(),
        Err(UnknownVariant::new("NOT_A_REAL_VALUE"))
    );
}

#[test]
fn representative_enums_parse_strictly() {
    parses_strictly::<Sparte>();
    parses_strictly::<Mengeneinheit>();
    parses_strictly::<BoTyp>();
    parses_strictly::<ComTyp>();
}

/// Parsing and the lenient serde path disagree on purpose.
#[cfg(feature = "json")]
#[test]
fn deserialize_stays_lenient() {
    let lenient: Sparte = serde_json::from_str("\"STORM\"").unwrap();
    assert_eq!(lenient, Sparte::from_wire_lenient("STORM"));
    assert_eq!(serde_json::to_string(&lenient).unwrap(), "\"STORM\"");
    assert!("STORM".parse::<Sparte>().is_err());
}

/// The impl comes from one macro, so the behaviour test above
/// covers every enum that has it. This pins that every enum does: one
/// macro call per enum schema in the committed snapshot.
#[test]
fn every_generated_enum_implements_from_str() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    let snapshot = std::fs::read_dir(root.join("generator/schemas"))
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.is_dir())
        .expect("one schema snapshot");
    let enum_schemas = std::fs::read_dir(snapshot.join("enum"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .count();

    let impls = std::fs::read_dir(root.join("src/generated/v202607"))
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| {
            std::fs::read_to_string(e.path())
                .unwrap()
                .contains("crate::enums::bo4e_enum!")
        })
        .count();

    assert_eq!(impls, enum_schemas);
}
