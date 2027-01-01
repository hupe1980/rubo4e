//! Integration tests for `AnyBo` dynamic dispatch.
//!
//! Verifies:
//! - Each known BO type round-trips correctly through `AnyBo::deserialize`.
//! - `AnyBo::bo_type()` returns the correct `BoTyp` discriminant.
//! - Serializing `AnyBo` produces the same JSON as serializing the inner type directly.
//! - An unrecognised `_typ` gives `Unknown`, which keeps it.
//!
//! Run with:
//! ```text
//! cargo test --test any_bo --features json,versioned
//! ```

#[cfg(all(feature = "json", feature = "versioned"))]
mod any_bo_tests {
    use rubo4e::v202607::{AnyBo, BoTyp, Lastgang, Marktlokation, Messlokation, Rechnung, Vertrag};

    // ── Helpers ──────────────────────────────────────────────────────────────

    /// Deserialize `json` as `AnyBo`, assert the variant matches `expected_typ`,
    /// then re-serialize and assert structural equality with the original JSON.
    fn assert_any_bo_roundtrip(json: &str, expected_typ: BoTyp) {
        let any: AnyBo = serde_json::from_str(json)
            .unwrap_or_else(|e| panic!("AnyBo deserialization failed: {e}\ninput: {json}"));
        assert_eq!(
            any.bo_type(),
            expected_typ,
            "bo_type() mismatch for input: {json}"
        );
        // Re-serialize and compare as Value trees for structural equality.
        let original: serde_json::Value =
            serde_json::from_str(json).expect("parse original as Value");
        let reserialized: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&any).expect("serialize AnyBo"))
                .expect("re-parse serialized AnyBo");
        assert_eq!(
            original, reserialized,
            "AnyBo round-trip changed JSON structure for {expected_typ:?}"
        );
    }

    // ── Per-type dispatch tests ───────────────────────────────────────────────

    #[test]
    fn marktlokation_dispatch() {
        let json = r#"{"_typ":"MARKTLOKATION","_version":"202607.0.0"}"#;
        assert_any_bo_roundtrip(json, BoTyp::Marktlokation);
    }

    #[test]
    fn messlokation_dispatch() {
        let json = r#"{"_typ":"MESSLOKATION","_version":"202607.0.0"}"#;
        assert_any_bo_roundtrip(json, BoTyp::Messlokation);
    }

    #[test]
    fn vertrag_dispatch() {
        let json = r#"{"_typ":"VERTRAG","_version":"202607.0.0"}"#;
        assert_any_bo_roundtrip(json, BoTyp::Vertrag);
    }

    #[test]
    fn rechnung_dispatch() {
        let json = r#"{"_typ":"RECHNUNG","_version":"202607.0.0"}"#;
        assert_any_bo_roundtrip(json, BoTyp::Rechnung);
    }

    #[test]
    fn lastgang_dispatch() {
        // Lastgang requires zeitIntervallLaenge (non-optional Menge field).
        let json = r#"{"_typ":"LASTGANG","_version":"202607.0.0","zeitIntervallLaenge":{}}"#;
        assert_any_bo_roundtrip(json, BoTyp::Lastgang);
    }

    #[test]
    fn energiemenge_dispatch() {
        let json = r#"{"_typ":"ENERGIEMENGE","_version":"202607.0.0"}"#;
        assert_any_bo_roundtrip(json, BoTyp::Energiemenge);
    }

    #[test]
    fn geschaeftspartner_dispatch() {
        let json = r#"{"_typ":"GESCHAEFTSPARTNER","_version":"202607.0.0"}"#;
        assert_any_bo_roundtrip(json, BoTyp::Geschaeftspartner);
    }

    // ── Golden file round-trips through AnyBo ────────────────────────────────

    #[test]
    fn marktlokation_golden_minimal() {
        let json = include_str!("golden/marktlokation_minimal.json");
        assert_any_bo_roundtrip(json, BoTyp::Marktlokation);
    }

    #[test]
    fn marktlokation_golden_typical() {
        let json = include_str!("golden/marktlokation_typical.json");
        assert_any_bo_roundtrip(json, BoTyp::Marktlokation);
    }

    #[test]
    fn vertrag_golden_typical() {
        let json = include_str!("golden/vertrag_typical.json");
        assert_any_bo_roundtrip(json, BoTyp::Vertrag);
    }

    #[test]
    fn rechnung_golden_typical() {
        let json = include_str!("golden/rechnung_typical.json");
        assert_any_bo_roundtrip(json, BoTyp::Rechnung);
    }

    // ── Unknown variant ───────────────────────────────────────────────────────

    #[test]
    fn unknown_typ_produces_unknown_variant() {
        let json = r#"{"_typ":"ZUKUNFTSTYP","_version":"202607.0.0","someField":"value"}"#;
        let any: AnyBo = serde_json::from_str(json).expect("AnyBo::Unknown should parse");
        assert_eq!(
            any.bo_type(),
            BoTyp::from_wire_lenient("ZUKUNFTSTYP"),
            "the type is kept"
        );
        if let AnyBo::Unknown { typ, .. } = any {
            assert_eq!(
                typ, "ZUKUNFTSTYP",
                "Unknown::typ should preserve the _typ value"
            );
        } else {
            panic!("expected AnyBo::Unknown but got a known variant");
        }
    }

    #[test]
    fn empty_typ_produces_unknown_variant() {
        let json = r#"{"_typ":"","_version":"202607.0.0"}"#;
        let any: AnyBo = serde_json::from_str(json).expect("AnyBo should accept empty _typ");
        assert!(any.bo_type().is_unknown());
    }

    // ── From impls ────────────────────────────────────────────────────────────

    #[test]
    fn from_marktlokation_into_any_bo() {
        let malo = Marktlokation::default();
        let any: AnyBo = malo.into();
        assert_eq!(any.bo_type(), BoTyp::Marktlokation);
    }

    #[test]
    fn from_vertrag_into_any_bo() {
        let v = Vertrag::default();
        let any: AnyBo = v.into();
        assert_eq!(any.bo_type(), BoTyp::Vertrag);
    }

    #[test]
    fn from_rechnung_into_any_bo() {
        let r = Rechnung::default();
        let any: AnyBo = r.into();
        assert_eq!(any.bo_type(), BoTyp::Rechnung);
    }

    #[test]
    fn from_lastgang_into_any_bo() {
        let l = Lastgang {
            zeit_intervall_laenge: None,
            typ: Some(rubo4e::v202607::BoTyp::Lastgang),
            id: None,
            marktlokation: None,
            messgroesse: None,
            messlokation: None,
            obis_kennzahl: None,
            sparte: None,
            version: None,
            werte: None,
            zusatz_attribute: None,
            _additional: Default::default(),
        };
        let any: AnyBo = l.into();
        assert_eq!(any.bo_type(), BoTyp::Lastgang);
    }

    #[test]
    fn from_messlokation_into_any_bo() {
        let m = Messlokation::default();
        let any: AnyBo = m.into();
        assert_eq!(any.bo_type(), BoTyp::Messlokation);
    }
}

/// A concrete BO's `TYP` describes the **Rust type**, not the `_typ` the payload
/// carried — otherwise a `match` on it takes the branch the sender named.
/// `AnyBo` is the type that dispatches on a payload's claim.
#[test]
#[cfg(all(feature = "json", feature = "versioned"))]
fn a_concrete_bo_reports_its_own_type_not_the_payloads_claim() {
    use rubo4e::current::{BoTyp, Marktlokation, Vertrag};
    use rubo4e::Bo4eTyped;

    let malo: Marktlokation =
        serde_json::from_str(r#"{"_typ":"VERTRAG","marktlokationsId":"51238696781"}"#)
            .expect("the lenient decode succeeds — that is the point");

    assert_eq!(Marktlokation::TYP, BoTyp::Marktlokation);
    // The payload's own claim is preserved, so the mismatch stays detectable.
    assert_eq!(malo.typ, Some(BoTyp::Vertrag));
    assert_ne!(malo.typ, Some(Marktlokation::TYP));

    // A `_typ` the schema does not define decodes to the catch-all, and still
    // does not change what the value is.
    let v: Vertrag = serde_json::from_str(r#"{"_typ":"NOT_A_BO"}"#).expect("lenient");
    assert_eq!(Vertrag::TYP, BoTyp::Vertrag);
    assert_eq!(v.typ, Some(BoTyp::from_wire_lenient("NOT_A_BO")));

    // …and a payload with no `_typ` at all leaves the constant unchanged.
    let bare: Vertrag = serde_json::from_str("{}").expect("valid");
    assert_eq!(bare.typ, None);
}

/// `AnyBo` carries every `Bo4eObject` fact, since it is what a heterogeneous
/// collection uses in place of a trait object — plus the `Clone`, `PartialEq`,
/// and serde impls a trait object cannot have.
#[test]
#[cfg(all(feature = "json", feature = "versioned"))]
fn any_bo_carries_every_bo4e_object_fact() {
    use rubo4e::current::{AnyBo, BoTyp, Marktlokation, Vertrag};

    // The heterogeneous collection the `dyn` doctest used to build.
    let objects: Vec<AnyBo> = vec![Vertrag::default().into(), Marktlokation::default().into()];

    assert_eq!(
        objects.iter().map(AnyBo::bo_type).collect::<Vec<_>>(),
        [BoTyp::Vertrag, BoTyp::Marktlokation]
    );
    assert_eq!(
        objects.iter().map(AnyBo::typ_wire).collect::<Vec<_>>(),
        ["VERTRAG", "MARKTLOKATION"]
    );

    // …and the things a trait object could not do.
    assert_eq!(objects.clone(), objects);
    let json = serde_json::to_string(&objects[0]).expect("serializes");
    assert!(json.contains(r#""_typ":"VERTRAG""#), "{json}");
}

/// A type this schema does not define keeps the `_typ` it stated.
#[test]
#[cfg(all(feature = "json", feature = "versioned"))]
fn any_bo_facts_are_honest_about_the_unknown_variant() {
    use rubo4e::current::AnyBo;

    let bo: AnyBo = serde_json::from_str(r#"{"_typ":"MARKTROLLENWECHSEL","x":1}"#)
        .expect("an unknown _typ decodes to the catch-all");

    assert!(bo.bo_type().is_unknown());
    assert_eq!(bo.typ_wire(), "MARKTROLLENWECHSEL");
}
