//! `from_json`: limits, strictness, errors and fidelity.
#![cfg(feature = "json")]

use rubo4e::current::{
    Adresse, AnyBo, BoTyp, Landescode, Lastgang, Marktlokation, Rechnung, Sparte, Vertrag,
    ZusatzAttribut,
};
use rubo4e::json::{
    Bo4eExtensionData, Bo4eJsonExt, ExtensionInsertError, JsonError, JsonErrorKind, JsonOptions,
};
use serde_json::{json, Value};

fn value(text: &str) -> Value {
    serde_json::from_str(text).expect("valid JSON")
}

fn error<T: Bo4eJsonExt + std::fmt::Debug>(text: &str) -> JsonError {
    T::from_json(text).expect_err(text)
}

// ─── Limits ──────────────────────────────────────────────────────────────────

/// Two bytes on the wire become a whole struct, so the number of objects is
/// what bounds memory.
#[test]
fn a_document_of_empty_objects_stops_at_the_limit() {
    let many = format!("[{}{{}}]", "{},".repeat(333_000));
    for text in [
        format!(r#"{{"_typ":"RECHNUNG","rechnungspositionen":{many}}}"#),
        format!(r#"{{"_typ":"FUTURE","x":{many}}}"#),
        format!(r#"{{"_typ":"RECHNUNG","zusatzAttribute":[{{"wert":{many}}}]}}"#),
    ] {
        let error = error::<AnyBo>(&text);
        assert_eq!(
            error.kind(),
            &JsonErrorKind::TooManyContainers { limit: 100_000 }
        );
    }
}

#[test]
fn each_limit_reports_itself() {
    let text = r#"{"lokationsadresse":{"x":[[1]],"y":"[[[[ \" {{{{ \\"}}"#;
    let read =
        |o: JsonOptions| Marktlokation::from_json_with(text, &o).map_err(|e| e.kind().clone());
    let options = JsonOptions::new();

    assert!(read(options.clone()).is_ok());
    assert!(read(
        options
            .clone()
            .max_depth(4)
            .max_containers(4)
            .max_bytes(text.len())
    )
    .is_ok());
    assert_eq!(
        read(options.clone().max_depth(3)).unwrap_err(),
        JsonErrorKind::TooDeep { limit: 3 }
    );
    assert_eq!(
        read(options.clone().max_containers(3)).unwrap_err(),
        JsonErrorKind::TooManyContainers { limit: 3 }
    );
    // x, y, [[1]], [1], 1 and the outer field: text and value count alike.
    assert!(read(options.clone().max_values(5)).is_ok());
    assert_eq!(
        read(options.clone().max_values(4)).unwrap_err(),
        JsonErrorKind::TooManyValues { limit: 4 }
    );
    assert_eq!(
        read(options.max_bytes(10)).unwrap_err(),
        JsonErrorKind::TooLarge { limit: 10 }
    );
}

#[test]
fn nesting_is_limited_by_default_for_text_and_values() {
    let deep = |n: usize| format!(r#"{{"x":{}1{}}}"#, "[".repeat(n), "]".repeat(n));
    assert!(Marktlokation::from_json(deep(63)).is_ok());
    for levels in [64, 400] {
        let error = Marktlokation::from_json(deep(levels)).unwrap_err();
        assert_eq!(error.kind(), &JsonErrorKind::TooDeep { limit: 64 });
    }
    // The most the parser reads, whatever the option says.
    let most = JsonOptions::new().max_depth(1_000);
    assert!(Marktlokation::from_json_with(deep(126), &most).is_ok());
    let error = Marktlokation::from_json_with(deep(127), &most).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::TooDeep { limit: 127 });
    assert!(AnyBo::from_json(deep(400)).is_err());

    let mut nested = json!(1);
    for _ in 0..400 {
        nested = json!([nested]);
    }
    let error = Marktlokation::from_json_value(&json!({ "x": nested })).unwrap_err();
    assert_eq!(error.kind(), &JsonErrorKind::TooDeep { limit: 64 });
}

/// Scalars take memory too: two bytes of `0,` become 32 once read.
#[test]
fn the_number_of_values_is_limited_by_default() {
    let zeros = |n: usize| format!(r#"{{"x":[0{}]}}"#, ",0".repeat(n - 1));
    assert!(Marktlokation::from_json(zeros(999_999)).is_ok());
    let limit = JsonErrorKind::TooManyValues { limit: 1_000_000 };
    let text = zeros(1_000_000);
    assert_eq!(Marktlokation::from_json(&text).unwrap_err().kind(), &limit);
    let error = Marktlokation::from_json_value(&value(&text)).unwrap_err();
    assert_eq!(error.kind(), &limit);
}

#[test]
fn an_error_about_many_findings_stays_short() {
    let fields: Vec<_> = (0..100).map(|i| format!(r#""f{i}":0"#)).collect();
    let text = format!("{{{}}}", fields.join(","));
    let options = JsonOptions::new().deny_unknown_fields(true);
    let error = Marktlokation::from_json_with(&text, &options).unwrap_err();
    assert!(error.to_string().ends_with("f19, and 80 more"), "{error}");
    let JsonErrorKind::UnknownFields(all) = error.kind() else {
        panic!("{error}");
    };
    assert_eq!(all.paths.len(), 100);
}

/// RUSTSEC-2026-0650: older `serde_json` let its private `RawValue` key smuggle
/// nesting past the depth limit. Returning at all is the point.
#[test]
fn a_raw_value_key_does_not_bypass_the_depth_limit() {
    let mut nested = "1".to_string();
    for _ in 0..400 {
        let text = format!("{}{nested}{}", "[".repeat(120), "]".repeat(120))
            .replace('\\', "\\u005c")
            .replace('"', "\\u0022");
        nested = format!(r#"{{"$serde_json::private::RawValue":"{text}"}}"#);
    }
    let text = format!(r#"{{"_typ":"MARKTLOKATION","attack":{nested}}}"#);
    let _ = serde_json::from_str::<Marktlokation>(&text);
    let _ = Marktlokation::from_json(&text);
}

// ─── Strictness ──────────────────────────────────────────────────────────────

#[test]
fn exactly_one_document_is_read() {
    let body = r#"{"marktlokationsId":"51238696781"}"#;
    for tail in [" GARBAGE", "{}", "[1]", "null", "\u{0}", ","] {
        let text = format!("{body}{tail}");
        assert!(Marktlokation::from_json(&text).is_err(), "{tail:?}");
        assert!(AnyBo::from_json(text.replacen('{', r#"{"_typ":"FUTURE","#, 1)).is_err());
    }
    for tail in [" ", "\r\n\t"] {
        assert!(Marktlokation::from_json(format!("{body}{tail}")).is_ok());
    }
    assert!(Marktlokation::from_json(format!("\u{feff}{body}")).is_ok());
    assert!(Marktlokation::from_json(b"\xff\xfe").is_err());
}

#[test]
fn a_document_of_another_type_is_refused() {
    // The second one also fails on a field. The type is the better message.
    for text in [
        r#"{"_typ":"VERTRAG"}"#,
        r#"{"marktlokationsId":"nonsense","_typ":"VERTRAG"}"#,
    ] {
        assert_eq!(
            error::<Marktlokation>(text).kind(),
            &JsonErrorKind::WrongType {
                expected: "MARKTLOKATION",
                found: "VERTRAG".to_owned()
            }
        );
    }
    assert!(Marktlokation::from_json(r#"{"_typ":null}"#).is_ok());
    assert!(Marktlokation::from_json("{}").is_ok());
    // Plain serde stays lenient.
    assert!(serde_json::from_str::<Marktlokation>(r#"{"_typ":"VERTRAG"}"#).is_ok());
}

#[test]
fn any_bo_needs_a_type() {
    for text in ["{}", r#"{"_typ":null}"#] {
        assert_eq!(error::<AnyBo>(text).kind(), &JsonErrorKind::MissingType);
        assert!(serde_json::from_str::<AnyBo>(text).is_err());
    }
    for text in ["[]", "1", "null", r#"{"_typ":1}"#] {
        assert!(AnyBo::from_json(text).is_err(), "{text}");
        assert!(serde_json::from_str::<AnyBo>(text).is_err(), "{text}");
    }
}

#[test]
fn a_repeated_field_is_refused_wherever_it_sits() {
    for text in [
        r#"{"_typ":"RECHNUNG","rechnungsnummer":"1","rechnungsnummer":"2"}"#,
        r#"{"_typ":"RECHNUNG","x":1,"x":2}"#,
        r#"{"_typ":"RECHNUNG","x":{"a":1,"a":2}}"#,
        r#"{"_typ":"RECHNUNG","zusatzAttribute":[{"wert":[{"a":1,"a":2}]}]}"#,
        r#"{"_typ":"FUTURE","x":{"a":1,"a":2}}"#,
        r#"{"_typ":"FUTURE","_typ":"RECHNUNG"}"#,
    ] {
        assert!(AnyBo::from_json(text).is_err(), "{text}");
        assert!(serde_json::from_str::<AnyBo>(text).is_err(), "{text}");
    }
}

#[test]
fn unknown_fields_and_values_are_refused_on_request() {
    let fields = JsonOptions::new().deny_unknown_fields(true);
    let values = JsonOptions::new().deny_unknown_values(true);

    let text = r#"{"lokationsadresse":{"strase":"x"}}"#;
    let e = Marktlokation::from_json_with(text, &fields).unwrap_err();
    assert!(e.to_string().contains("lokationsadresse.strase"), "{e}");
    assert!(Marktlokation::from_json_with(text, &values).is_ok());

    let text = r#"{"sparte":"PLASMA","lokationsadresse":{"_typ":"BETRAG"}}"#;
    let e = Marktlokation::from_json_with(text, &values).unwrap_err();
    assert!(
        e.to_string()
            .contains(r#"lokationsadresse._typ = "BETRAG", sparte = "PLASMA""#),
        "{e}"
    );
    assert!(Marktlokation::from_json_with(text, &fields).is_ok());

    let unknown = r#"{"_typ":"FUTURE"}"#;
    assert!(AnyBo::from_json_with(unknown, &fields).is_err());
    assert!(AnyBo::from_json_with(unknown, &values).is_err());
}

/// An enum is a string on the wire and nothing else.
#[test]
fn an_enum_is_read_from_a_string_only() {
    for bad in [r#"{"STROM":null}"#, "1", r#"["STROM"]"#] {
        let text = format!(r#"{{"sparte":{bad}}}"#);
        assert!(Marktlokation::from_json(&text).is_err(), "{text}");
    }
}

// ─── Errors ──────────────────────────────────────────────────────────────────

#[test]
fn an_error_names_the_field_and_the_position() {
    let text = "{\"rechnungspositionen\":[{},\n {\"einzelpreis\":{\"wert\":[]}}]}";
    let from_text = error::<Rechnung>(text);
    assert_eq!(
        from_text.path(),
        Some("rechnungspositionen[1].einzelpreis.wert")
    );
    assert_eq!(from_text.line(), Some(2));
    assert!(matches!(from_text.kind(), JsonErrorKind::Data(_)));

    let from_value = Rechnung::from_json_value(&value(text)).unwrap_err();
    assert_eq!(from_value.path(), from_text.path());
    assert_eq!(from_value.line(), None);

    let typed = text.replacen('{', r#"{"_typ":"RECHNUNG","#, 1);
    assert_eq!(error::<AnyBo>(&typed).path(), from_text.path());

    assert!(matches!(
        error::<Rechnung>(r#"{"a":"#).kind(),
        JsonErrorKind::Syntax(_)
    ));
}

#[test]
fn an_error_does_not_repeat_other_fields_or_long_values() {
    let text = r#"{"kundenname":"Erika Mustermann","gesamtnetto":{"wert":[],"notiz":"Erika"}}"#;
    let message = error::<Rechnung>(text).to_string();
    assert!(!message.contains("Erika"), "{message}");

    let text = format!(r#"{{"istStorno":"{}"}}"#, "ä".repeat(100_000));
    assert!(error::<Rechnung>(&text).to_string().len() < 1_000);
    let text = format!(r#"{{"_typ":"{}"}}"#, "A".repeat(100_000));
    assert!(error::<Rechnung>(&text).to_string().len() < 1_000);
}

// ─── Fidelity ────────────────────────────────────────────────────────────────

/// A relay writes back what a newer sender wrote.
#[test]
fn unknown_values_fields_and_types_survive() {
    for text in [
        r#"{"_typ":"MARKTLOKATION","sparte":"WASSERSTOFF","neu":{"b":[1,null,2.5],"a":""}}"#,
        r#"{"_typ":"MARKTLOKATION","lokationsadresse":{"_typ":"ADRESSE_2","landescode":"XX"}}"#,
        r#"{"_typ":"FUTURE","b":1,"a":{"c":[]}}"#,
    ] {
        let bo = AnyBo::from_json(text).unwrap();
        assert_eq!(value(&bo.to_json().unwrap()), value(text));
        assert_eq!(value(&bo.to_json_canonical().unwrap()), value(text));
        assert_eq!(AnyBo::from_json_value(&value(text)).unwrap(), bo);
        assert_eq!(serde_json::from_str::<AnyBo>(text).unwrap(), bo);
    }
    let malo = Marktlokation::from_json(r#"{"sparte":"WASSERSTOFF"}"#).unwrap();
    assert_eq!(malo.sparte, Some(Sparte::from_wire_lenient("WASSERSTOFF")));
    assert_eq!(
        AnyBo::from_json(r#"{"_typ":"FUTURE"}"#).unwrap().bo_type(),
        BoTyp::from_wire_lenient("FUTURE")
    );
}

/// The schema gives `landescode` the default `DE`, so absent and `null` differ.
#[test]
fn a_schema_default_is_honoured() {
    assert_eq!(Adresse::default().landescode, Some(Landescode::De));
    let absent = Adresse::from_json("{}").unwrap();
    assert_eq!(absent.landescode, Some(Landescode::De));
    let null = Adresse::from_json(r#"{"landescode":null}"#).unwrap();
    assert_eq!(null.landescode, None);
    assert_eq!(
        value(&null.to_json().unwrap()),
        json!({ "landescode": null })
    );
}

#[test]
fn metadata_is_written_first() {
    let text = Vertrag {
        id: Some("7".into()),
        beschreibung: Some("x".into()),
        ..Default::default()
    }
    .to_json()
    .unwrap();
    assert!(
        text.starts_with(r#"{"_typ":"VERTRAG","_version":"202607.1.0","_id":"7","#),
        "{text}"
    );
}

#[test]
fn canonical_output_sorts_every_object_and_escapes_keys() {
    let keys = [
        "a\"b", "a\\b", "\u{1}", "\n", "ä", "\u{ffff}", "😀", "Z", "",
    ];
    let mut adresse = Adresse::default();
    for key in keys {
        adresse
            .set_extension(key, json!({ "b": 1, key: [{ "z": 0, "a": "\u{7f}\t" }] }))
            .unwrap();
    }
    let text = adresse.to_json_canonical().unwrap();
    assert_eq!(
        Adresse::from_json(&text).unwrap().extension_data().len(),
        keys.len()
    );
    assert_eq!(value(&text), value(&adresse.to_json().unwrap()));
    // The order the reader keeps is the order of the text.
    let read = Adresse::from_json(&text).unwrap();
    let mut sorted = keys;
    sorted.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
    assert!(read.extension_data().keys().eq(sorted));
    // RFC 8785 sorts by UTF-16 unit, which puts the emoji before U+FFFF.
    assert!(text.find('😀').unwrap() < text.find('\u{ffff}').unwrap());
    assert!(text.contains(r#"{"a":"\u007f\t","z":0}"#.replace("\\u007f", "\u{7f}").as_str()));
}

// ─── Extension fields ────────────────────────────────────────────────────────

#[test]
fn an_extension_field_cannot_shadow_a_schema_field() {
    let mut adresse = Adresse::default();
    assert_eq!(
        adresse.set_extension("ort", "Bonn"),
        Err(ExtensionInsertError::SchemaField { key: "ort".into() })
    );
    assert_eq!(adresse.set_extension("etage", 3), Ok(None));
    assert_eq!(adresse.set_extension("etage", 4), Ok(Some(json!(3))));
    assert_eq!(adresse.remove_extension("etage"), Some(json!(4)));
    assert!(!adresse.has_extension_data());
    assert_eq!(adresse, Adresse::default());
}

#[test]
fn a_number_in_free_form_data_keeps_its_value() {
    let text = r#"{"wert":[0.1,1e300,-5,18446744073709551615,0.30000000000000004]}"#;
    let attribut = ZusatzAttribut::from_json(text).unwrap();
    assert_eq!(value(&attribut.to_json().unwrap()), value(text));
}

/// A year of quarter-hour values fits the default limits.
#[test]
fn a_year_of_quarter_hours_is_read() {
    let item = r#"{"_typ":"ZEITREIHENWERT","wert":"1.5","status":"ABGELESEN","zeitraum":{"_typ":"ZEITRAUM","startdatum":"2026-01-01"}}"#;
    let werte = vec![item; 35_136].join(",");
    let text = format!(
        r#"{{"_typ":"LASTGANG","messgroesse":"KWH","zeitIntervallLaenge":{{"wert":15,"einheit":"MINUTE"}},"werte":[{werte}]}}"#
    );
    let lastgang = Lastgang::from_json(&text).unwrap();
    assert_eq!(lastgang.werte.unwrap().len(), 35_136);
}

/// Also run with `rust_decimal/serde-float` on (`just test-foreign-features`),
/// which makes `Decimal` itself write numbers.
#[test]
fn amounts_are_written_as_strings_in_every_build() {
    let text = r#"{"_typ":"BETRAG","wert":"12345678901234567890.12"}"#;
    let betrag = rubo4e::current::Betrag::from_json(text).unwrap();
    for written in [
        betrag.to_json().unwrap(),
        betrag.to_json_canonical().unwrap(),
        serde_json::to_string(&betrag).unwrap(),
    ] {
        assert_eq!(value(&written)["wert"], "12345678901234567890.12");
    }
}
