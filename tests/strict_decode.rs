//! Integration tests for the recursive strict-decode walker (`Bo4eStrict`):
//! every unknown value is found wherever it sits, with its path and its text.
//!
//! Run with:
//! ```text
//! cargo test --test strict_decode --features versioned,json,decimal
//! ```

#![cfg(feature = "versioned")]

use rubo4e::current::{Mengeneinheit, Zaehler, Zaehlertyp, Zaehlwerk};
use rubo4e::Bo4eStrict;

#[test]
fn clean_value_has_no_unknown_enums() {
    let z = Zaehler {
        zaehlertyp: Some(Zaehlertyp::Wasserzaehler),
        zaehlwerke: Some(vec![Zaehlwerk {
            einheit: Some(Mengeneinheit::Kwh),
            ..Default::default()
        }]),
        ..Default::default()
    };
    assert!(z.ensure_known_enums().is_ok());
}

#[test]
fn finds_top_level_and_nested_unknown_enums_with_paths() {
    let z = Zaehler {
        zaehlertyp: Some(Zaehlertyp::from_wire_lenient("NEU")),
        zaehlwerke: Some(vec![
            Zaehlwerk {
                einheit: Some(Mengeneinheit::Kwh), // known
                ..Default::default()
            },
            Zaehlwerk {
                einheit: Some(Mengeneinheit::from_wire_lenient("NEU")), // out-of-schema, at index 1
                ..Default::default()
            },
        ]),
        ..Default::default()
    };

    let err = z.ensure_known_enums().unwrap_err();
    assert_eq!(err.paths(), ["zaehlertyp", "zaehlwerke[1].einheit"]);
    assert_eq!(err.found[1].value, "NEU");
    // Error message is human-readable and lists the paths.
    let msg = err.to_string();
    assert!(msg.contains("zaehlertyp"), "{msg}");
    assert!(msg.contains("zaehlwerke[1].einheit"), "{msg}");
}

#[test]
fn none_valued_enum_fields_are_not_reported() {
    // A `None` enum field is absent, not `Unknown` — it must not be flagged.
    let z = Zaehler {
        zaehlertyp: None,
        ..Default::default()
    };
    assert!(z.ensure_known_enums().is_ok());
}

// ─── The real ingest-boundary flow: lenient decode → strict check ──────────

#[cfg(feature = "json")]
#[test]
fn lenient_json_decode_then_strict_reject() {
    // A payload with a typo'd enum value: serde maps it to Unknown (no error)...
    let json = serde_json::json!({
        "_typ": "ZAEHLER",
        "zaehlertyp": "WASSERZAEHLER",
        "zaehlwerke": [
            { "_typ": "ZAEHLWERK", "einheit": "KWH" },
            { "_typ": "ZAEHLWERK", "einheit": "NOT_A_REAL_UNIT" }
        ]
    });
    let z: Zaehler = serde_json::from_value(json).expect("lenient decode succeeds");

    // ...and the strict check rejects it, pinpointing the offending path.
    let err = z.ensure_known_enums().unwrap_err();
    assert_eq!(err.paths(), ["zaehlwerke[1].einheit"]);
}

// ─── AnyBo delegates into the inner BO, and flags an unknown discriminant ──

#[cfg(feature = "json")]
#[test]
fn any_bo_strict_delegates_and_flags_unknown_typ() {
    use rubo4e::current::AnyBo;

    // Known BO with a nested unknown enum → path reported without a wrapper prefix.
    let z = Zaehler {
        zaehlertyp: Some(Zaehlertyp::from_wire_lenient("NEU")),
        ..Default::default()
    };
    let any: AnyBo = z.into();
    assert_eq!(
        any.ensure_known_enums().unwrap_err().paths(),
        ["zaehlertyp"]
    );

    // Unknown `_typ` discriminant is itself out-of-schema.
    let unknown: AnyBo = serde_json::from_value(serde_json::json!({
        "_typ": "SOME_FUTURE_BO",
        "foo": 1
    }))
    .unwrap();
    assert_eq!(unknown.ensure_known_enums().unwrap_err().paths(), ["_typ"]);
}
