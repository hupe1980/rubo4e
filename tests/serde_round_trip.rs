//! E04-S20 & E04-S21 — serde round-trip and `_typ`/`_version` meta-field tests.
//!
//! These tests run under `--features versioned,serde` (the `serde` default is on).

#[cfg(feature = "versioned")]
mod serde_tests {
    use rubo4e::v202607::{BoTyp, Vertrag};

    /// E04-S21: A freshly constructed `Vertrag` with `_typ = BoTyp::Vertrag` must
    /// serialize to JSON that contains `"_typ":"VERTRAG"`.
    #[test]
    fn vertrag_typ_field_serializes() {
        // Vertrag::default() pre-fills typ via the custom Default impl.
        let v = Vertrag::default();
        let json = serde_json::to_string(&v).expect("serialization failed");
        assert!(
            json.contains("\"_typ\":\"VERTRAG\""),
            "_typ field not found in JSON output: {json}"
        );
    }

    /// E04-S20: Round-trip: serialize then deserialize → identical value.
    #[test]
    fn vertrag_serde_round_trip() {
        let original = Vertrag::default();
        let json = serde_json::to_string(&original).expect("serialize failed");
        let restored: Vertrag = serde_json::from_str(&json).expect("deserialize failed");
        assert_eq!(original.typ, restored.typ);
    }

    /// A `_typ` from a future release does not fail a plain serde read.
    #[test]
    fn an_unknown_typ_is_kept() {
        let v: Vertrag = serde_json::from_str(r#"{"_typ":"FUTURE"}"#).unwrap();
        assert_eq!(v.typ, Some(BoTyp::from_wire_lenient("FUTURE")));
    }
}

/// Unknown-field round-trip tests.
///
/// Verifies that unknown JSON keys survive deserialization → re-serialization
/// intact via the extension-data catch-all (requires `json` feature).
#[cfg(all(feature = "versioned", feature = "json"))]
mod extension_data_tests {
    use rubo4e::{json::Bo4eExtensionData, json::Bo4eJsonExt, v202607::Vertrag};

    /// A single unknown field round-trips through deserialize → re-serialize.
    #[test]
    fn single_unknown_field_survives_round_trip() {
        let json = r#"{"_customAttribute":"test-value","_typ":"VERTRAG"}"#;
        let v: Vertrag = serde_json::from_str(json).expect("deserialize failed");

        assert_eq!(
            v.extension_data()
                .get("_customAttribute")
                .and_then(|x| x.as_str()),
            Some("test-value"),
            "_customAttribute should be captured in extension data"
        );

        let out = v.to_json().expect("re-serialize failed");
        assert!(
            out.contains("\"_customAttribute\":\"test-value\""),
            "unknown field must survive re-serialization, got: {out}"
        );
    }

    /// Multiple unknown fields are all preserved, in insertion order.
    #[test]
    fn multiple_unknown_fields_preserve_insertion_order() {
        let json = r#"{"_ext_a":"alpha","_ext_b":"beta","_ext_c":"gamma"}"#;
        let v: Vertrag = serde_json::from_str(json).expect("deserialize failed");

        let keys: Vec<&str> = v.extension_data().keys().collect();
        assert_eq!(
            keys,
            ["_ext_a", "_ext_b", "_ext_c"],
            "insertion order must be preserved"
        );

        let out = v.to_json().expect("re-serialize failed");
        assert!(out.contains("\"_ext_a\":\"alpha\""), "missing _ext_a");
        assert!(out.contains("\"_ext_b\":\"beta\""), "missing _ext_b");
        assert!(out.contains("\"_ext_c\":\"gamma\""), "missing _ext_c");
    }

    /// A payload with zero unknown fields has empty extension data (not serialized).
    #[test]
    fn no_unknown_fields_gives_empty_additional() {
        let json = r#"{"_typ":"VERTRAG"}"#;
        let v: Vertrag = serde_json::from_str(json).expect("deserialize failed");
        assert!(
            v.extension_data().is_empty(),
            "extension data should be empty for a clean payload"
        );

        let out = v.to_json().expect("re-serialize failed");
        assert!(
            !out.contains("_additional"),
            "empty extension data must not appear in output"
        );
    }
}
