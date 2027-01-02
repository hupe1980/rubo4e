//! Compatibility with the other BO4E implementations, in both directions.
//!
//! `tests/compat/README.md` says how the documents are made.

/// The committed schema snapshot for the `current` series, found rather than
/// hard-coded so a BO4E patch release inside the series does not have to be
/// chased through the test suite.
#[cfg(feature = "json")]
fn pinned_schema_dir() -> std::path::PathBuf {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("generator/schemas");
    let mut matches: Vec<std::path::PathBuf> = std::fs::read_dir(&root)
        .unwrap_or_else(|e| panic!("reading {}: {e}", root.display()))
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("v202607"))
        })
        .collect();
    matches.sort();
    assert_eq!(
        matches.len(),
        1,
        "expected exactly one committed v202607 schema snapshot, found {matches:?}"
    );
    matches.pop().expect("checked len")
}

/// Documents written by the other implementations. Every file is the output of a
/// program in `tests/compat/generate/`, so what is pinned here is what those
/// libraries do, not what someone believed they do.
#[cfg(feature = "json")]
mod compat_tests {
    use rubo4e::json::{Bo4eExtensionData as _, Bo4eJsonExt as _, JsonErrorKind, JsonOptions};
    use rubo4e::v202607::{
        Energierichtung, Landescode, Marktlokation, Messlokation, Netzebene, Rechnung, Sparte,
        Vertrag, Vertragsart, Waehrungscode,
    };

    /// What `Display` writes, which is the same text whether decimals are
    /// `Decimal` or `String`.
    fn text<T: ToString>(value: &Option<T>) -> Option<String> {
        value.as_ref().map(ToString::to_string)
    }

    // ── BO4E-python: the same envelope, decimals as strings, `null` written out ──

    /// The reference implementation writes nothing this crate does not know.
    #[test]
    fn python_documents_hold_no_unknown_field_or_value() {
        let strict = JsonOptions::new()
            .deny_unknown_fields(true)
            .deny_unknown_values(true);
        Marktlokation::from_json_with(include_str!("compat/python/marktlokation.json"), &strict)
            .expect("marktlokation");
        Messlokation::from_json_with(include_str!("compat/python/messlokation.json"), &strict)
            .expect("messlokation");
        Vertrag::from_json_with(include_str!("compat/python/vertrag.json"), &strict)
            .expect("vertrag");
        Rechnung::from_json_with(include_str!("compat/python/rechnung.json"), &strict)
            .expect("rechnung");
    }

    #[test]
    fn python_marktlokation() {
        let malo =
            Marktlokation::from_json(include_str!("compat/python/marktlokation.json")).unwrap();
        assert_eq!(
            text(&malo.marktlokations_id).as_deref(),
            Some("51238696781")
        );
        assert_eq!(malo.sparte, Some(Sparte::Gas));
        assert_eq!(malo.energierichtung, Some(Energierichtung::Einsp));
        let adresse = malo.lokationsadresse.expect("lokationsadresse");
        assert_eq!(adresse.ort.as_deref(), Some("Berlin"));
        assert_eq!(adresse.landescode, Some(Landescode::De));
    }

    #[test]
    fn python_vertrag() {
        let vertrag = Vertrag::from_json(include_str!("compat/python/vertrag.json")).unwrap();
        assert_eq!(vertrag.vertragsnummer.as_deref(), Some("V-2025-001"));
        assert_eq!(vertrag.vertragsart, Some(Vertragsart::Energieliefervertrag));
        assert!(vertrag.vertragsbeginn.is_some());
    }

    #[test]
    fn python_rechnung() {
        let rechnung = Rechnung::from_json(include_str!("compat/python/rechnung.json")).unwrap();
        assert!(rechnung.rechnungsdatum.is_some());
        assert!(rechnung.rechnungsperiode.is_some());
        let brutto = rechnung.gesamtbrutto.expect("gesamtbrutto");
        assert_eq!(text(&brutto.wert).as_deref(), Some("119.00"));
        assert_eq!(brutto.waehrung, Some(Waehrungscode::Eur));
    }

    /// `Decimal("1E+2")` is written by Python as `"1E+2"`, and is a hundred.
    #[cfg(feature = "decimal")]
    #[test]
    fn python_exponent_is_a_number() {
        let rechnung = Rechnung::from_json(include_str!("compat/python/rechnung.json")).unwrap();
        let menge = rechnung.rechnungspositionen.unwrap().remove(0);
        assert_eq!(
            menge.positions_menge.unwrap().wert,
            Some(rust_decimal::Decimal::ONE_HUNDRED)
        );
    }

    // ── go-bo4e and BO4E.NET: a model that predates `_typ` and `_version` ────────

    /// Both name the envelope `boTyp` and `versionStruktur`. Nothing is lost:
    /// the names arrive as extension fields, and the object carries no `_typ`.
    #[test]
    fn the_older_envelope_is_kept_as_extension_fields() {
        for json in [
            include_str!("compat/go/marktlokation.json"),
            include_str!("compat/dotnet/marktlokation.json"),
        ] {
            let malo = Marktlokation::from_json(json).expect("readable");
            assert_eq!(
                text(&malo.marktlokations_id).as_deref(),
                Some("51238696781")
            );
            assert_eq!(malo.sparte, Some(Sparte::Strom));
            assert_eq!(malo.netzebene, Some(Netzebene::Nsp));
            assert_eq!(malo.typ, None);
            assert_eq!(malo.extension_data().get("boTyp").unwrap(), "MARKTLOKATION");
            assert_eq!(malo.extension_data().get("versionStruktur").unwrap(), "1");

            let error =
                Marktlokation::from_json_with(json, &JsonOptions::new().deny_unknown_fields(true))
                    .expect_err("two fields are unknown");
            assert!(matches!(error.kind(), JsonErrorKind::UnknownFields(_)));
        }
    }

    /// Go writes decimals as strings, .NET as numbers.
    #[test]
    fn amounts_survive_either_spelling() {
        let go = Rechnung::from_json(include_str!("compat/go/rechnung.json")).unwrap();
        let brutto = go.gesamtbrutto.expect("gesamtbrutto");
        assert_eq!(text(&brutto.wert).as_deref(), Some("595"));
        assert_eq!(brutto.waehrung, Some(Waehrungscode::Eur));

        let net = Rechnung::from_json(include_str!("compat/dotnet/rechnung.json")).unwrap();
        let wert = text(&net.gesamtbrutto.expect("gesamtbrutto").wert).expect("wert");
        assert_eq!(wert.parse::<f64>().unwrap(), 595.0);
        assert!(net.rechnungsdatum.is_some());
    }

    /// Without the options its library supplies, .NET writes an enum as its
    /// position in the C# declaration. That number means nothing here, and the
    /// error says where it was.
    #[test]
    fn an_enum_written_as_a_number_is_refused() {
        let error =
            Marktlokation::from_json(include_str!("compat/dotnet/marktlokation_plain.json"))
                .expect_err("`sparte` is a number");
        assert_eq!(error.path(), Some("sparte"));
    }
}

/// Fields BO4E declares as a plain string must stay `String`, whatever their
/// name resembles.
///
/// A wrong type here is never local to the field: a `Kontaktweg` whose
/// `kontaktwert` will not parse takes the whole `Geschaeftspartner` with it —
/// name, address, and VAT ID included.
#[cfg(feature = "json")]
mod schema_string_fields {
    use rubo4e::current::{
        Geschaeftspartner, Kontaktweg, MarktgebietInfo, StandorteigenschaftenStrom,
    };

    /// `Kontaktweg.kontaktwert` is *"Die Nummer oder E-Mail-Adresse"*.
    #[test]
    fn contact_value_accepts_an_email_address() {
        let kw: Kontaktweg =
            serde_json::from_str(r#"{"kontaktart":"E_MAIL","kontaktwert":"info@example.de"}"#)
                .expect("an e-mail address is a valid kontaktwert");
        assert_eq!(kw.kontaktwert.as_deref(), Some("info@example.de"));
    }

    /// The enclosing object is what actually breaks, so assert on that.
    #[test]
    fn geschaeftspartner_with_a_contact_method_deserializes_whole() {
        let body = r#"{"_typ":"GESCHAEFTSPARTNER",
            "organisationsname":"Stadtwerke Musterstadt GmbH",
            "umsatzsteuerId":"DE123456789",
            "kontaktwege":[
                {"kontaktart":"E_MAIL","kontaktwert":"info@example.de"},
                {"kontaktart":"FAX","kontaktwert":"+49 30 1234567-89"}
            ]}"#;
        let gp: Geschaeftspartner = serde_json::from_str(body).expect("must deserialize");
        assert_eq!(
            gp.organisationsname.as_deref(),
            Some("Stadtwerke Musterstadt GmbH")
        );
        assert_eq!(gp.umsatzsteuer_id.as_deref(), Some("DE123456789"));
        assert_eq!(gp.kontaktwege.as_deref().map(<[_]>::len), Some(2));
    }

    /// `MarktgebietInfo.marktgebiet` is *"Der Name des Marktgebietes"* — a name.
    /// `Marktlokation.marktgebiet`, which shares the name, is *"Code vom EIC"*.
    #[test]
    fn market_area_name_is_not_an_eic_code() {
        let info: MarktgebietInfo = serde_json::from_str(r#"{"marktgebiet":"NetConnect Germany"}"#)
            .expect("a market-area name is not an EIC code");
        assert_eq!(info.marktgebiet.as_deref(), Some("NetConnect Germany"));
    }

    /// `StandorteigenschaftenStrom.regelzone` is *"Der Name der Regelzone"*; the
    /// EIC lives in the neighbouring `regelzoneEic`.
    #[test]
    fn control_zone_name_is_not_an_eic_code() {
        let props: StandorteigenschaftenStrom =
            serde_json::from_str(r#"{"regelzone":"TenneT TSO GmbH"}"#)
                .expect("a control-zone name is not an EIC code");
        assert_eq!(props.regelzone.as_deref(), Some("TenneT TSO GmbH"));
    }

    /// The code half of a name/code pair is validated, the name half is not.
    #[test]
    fn control_zone_name_and_code_are_typed_separately() {
        let props: StandorteigenschaftenStrom = serde_json::from_str(
            r#"{"regelzone":"TenneT TSO GmbH","regelzoneEic":"10YDE-EON------1"}"#,
        )
        .expect("a name in the name field and an EIC in the EIC field");
        assert_eq!(props.regelzone.as_deref(), Some("TenneT TSO GmbH"));
        assert_eq!(
            props.regelzone_eic.as_ref().map(|e| e.as_ref()),
            Some("10YDE-EON------1")
        );
        assert!(
            serde_json::from_str::<StandorteigenschaftenStrom>(
                r#"{"regelzoneEic":"TenneT TSO GmbH"}"#
            )
            .is_err(),
            "the EIC field is documented as an EIC and must validate"
        );
    }

    /// The fields that genuinely do carry an EIC keep their validated type.
    #[test]
    fn marktlokation_eic_fields_stay_typed() {
        use rubo4e::current::Marktlokation;
        let malo: Marktlokation =
            serde_json::from_str(r#"{"_typ":"MARKTLOKATION","regelzone":"10YDE-EON------1"}"#)
                .expect("a real EIC must parse");
        assert_eq!(
            malo.regelzone.as_ref().map(|e| e.as_ref()),
            Some("10YDE-EON------1")
        );
        assert!(
            serde_json::from_str::<Marktlokation>(
                r#"{"_typ":"MARKTLOKATION","regelzone":"TenneT TSO GmbH"}"#
            )
            .is_err(),
            "this field is documented as an EIC code and must still validate"
        );
    }
}

/// A decimal arrives as a JSON string or a JSON number depending on which BO4E
/// implementation wrote the payload. Both must parse in **every** feature
/// configuration — with `decimal` the field is a `rust_decimal::Decimal`, without
/// it a `String` that keeps the lexical form.
#[cfg(feature = "json")]
mod decimal_spelling_tests {
    use rubo4e::current::Betrag;

    fn wert_of(json: &str) -> String {
        let b: Betrag = serde_json::from_str(json).expect("must deserialize");
        let wert = b.wert.expect("wert present");
        wert.to_string()
    }

    #[test]
    fn string_spelling_parses() {
        assert_eq!(wert_of(r#"{"wert":"119.00","waehrung":"EUR"}"#), "119.00");
    }

    #[test]
    fn number_spelling_parses() {
        // `119` and `119.5` cover the integer and float tokenizer paths.
        assert_eq!(wert_of(r#"{"wert":119,"waehrung":"EUR"}"#), "119");
        assert_eq!(wert_of(r#"{"wert":119.5,"waehrung":"EUR"}"#), "119.5");
    }

    /// Whichever spelling came in, the value goes back out as a string — the
    /// form BO4E-python emits.
    #[test]
    fn both_spellings_reserialize_as_strings() {
        use rubo4e::json::Bo4eJsonExt;
        for input in [r#"{"wert":"119.5"}"#, r#"{"wert":119.5}"#] {
            let b: Betrag = serde_json::from_str(input).expect("must deserialize");
            let out = b.to_json().expect("serialize");
            assert!(
                out.contains(r#""wert":"119.5""#),
                "unexpected output: {out}"
            );
        }
    }
}

/// Outbound direction: JSON that rubo4e *produces* must carry the same metadata
/// every other BO4E implementation emits.
///
/// The vectors above only prove rubo4e can read other implementations' output.
/// That leaves the opposite direction untested, which is how `_version` came to
/// be omitted from every freshly constructed value: the golden corpus round-trips
/// existing payloads, so it carried `_version` in from the input and never
/// exercised construction.
#[cfg(feature = "json")]
mod outbound_tests {
    use rubo4e::current::{Betrag, Marktlokation, Rechnung, Vertrag};
    use rubo4e::json::Bo4eJsonExt;
    use rubo4e::Bo4eTyped as _;

    /// Reference implementations stamp `_version` on every BO, and rubo4e knows
    /// the value statically — a caller should never have to supply it.
    #[test]
    fn constructed_bo_carries_typ_and_version() {
        let v = Vertrag::default();
        let json = v.to_json().expect("serialize");
        assert!(json.contains(r#""_typ":"VERTRAG""#), "missing _typ: {json}");
        assert!(
            json.contains(&format!(r#""_version":"{}""#, v.schema_version())),
            "missing _version: {json}"
        );
        // The series is what dispatch keys on and what this module promises;
        // the patch inside it moves with every BO4E release.
        assert_eq!(v.schema_series(), "202607");
        assert!(
            v.schema_version().starts_with("202607."),
            "schema_version {:?} left the series schema_series reports",
            v.schema_version()
        );
    }

    /// COMs carry `_typ` too.  Every BO4E COM schema pins `_typ` with a `const`,
    /// so pydantic stamps it on every component the reference implementation
    /// emits — a Rust-built `Betrag` that omits it is distinguishable from one
    /// produced anywhere else.
    #[test]
    fn constructed_com_carries_typ_and_version() {
        let json = Betrag::default().to_json().expect("serialize");
        assert!(json.contains(r#""_typ":"BETRAG""#), "missing _typ: {json}");
        assert!(
            json.contains(&format!(
                r#""_version":"{}""#,
                Marktlokation::default().schema_version()
            )),
            "missing _version: {json}"
        );
    }

    /// The `_version` wire value is the BO4E release **without** the `v` its git
    /// tag carries; read from the schema rather than hard-coded, so it stays true
    /// across releases.
    #[test]
    fn version_matches_the_schema_declared_default() {
        let declared =
            std::fs::read_to_string(super::pinned_schema_dir().join("bo/Marktlokation.json"))
                .expect("schema snapshot is committed");
        let schema: serde_json::Value = serde_json::from_str(&declared).expect("valid schema");
        let expected = schema["properties"]["_version"]["default"]
            .as_str()
            .expect("schema declares a _version default");

        assert_eq!(Marktlokation::default().version.as_deref(), Some(expected));
        assert_eq!(Marktlokation::default().schema_version(), expected);
        assert!(
            !expected.starts_with('v'),
            "BO4E declares _version without the tag's `v` prefix; got {expected:?}"
        );
    }

    /// Every generated `_typ` default must equal the `const` its schema pins,
    /// for BOs and COMs alike.  A discriminant derived from the type name instead
    /// would silently drift the day BO4E names one differently.
    #[test]
    fn typ_defaults_match_the_schema_constants() {
        use rubo4e::current::{Adresse, Menge, Vorauszahlung, Zeitraum};

        for (json, want) in [
            (Marktlokation::default().to_json().unwrap(), "MARKTLOKATION"),
            (Rechnung::default().to_json().unwrap(), "RECHNUNG"),
            (Vertrag::default().to_json().unwrap(), "VERTRAG"),
            (Adresse::default().to_json().unwrap(), "ADRESSE"),
            (Menge::default().to_json().unwrap(), "MENGE"),
            (Zeitraum::default().to_json().unwrap(), "ZEITRAUM"),
            (Vorauszahlung::default().to_json().unwrap(), "VORAUSZAHLUNG"),
        ] {
            assert!(
                json.contains(&format!(r#""_typ":"{want}""#)),
                "expected _typ {want}: {json}"
            );
        }
    }

    /// `_version` must reach nested COMs too, not just the root object.
    #[test]
    fn nested_com_carries_version() {
        let r = Rechnung {
            gesamtnetto: Some(Betrag::default()),
            ..Default::default()
        };
        let value: serde_json::Value =
            serde_json::from_str(&r.to_json().expect("serialize")).expect("valid json");
        assert!(
            value["gesamtnetto"]["_version"].is_string(),
            "nested COM lost _version: {value}"
        );
    }

    /// A payload that arrived stamped with a different series keeps that stamp:
    /// `_version` records the provenance of the data, and deserialization must
    /// not overwrite it with the version this crate was generated from.
    #[test]
    fn deserialized_version_is_not_overwritten() {
        let body =
            r#"{"_typ":"MARKTLOKATION","_version":"202501.0.0","marktlokationsId":"51238696781"}"#;
        let malo: Marktlokation = serde_json::from_str(body).expect("deserialize");
        assert_eq!(malo.version.as_deref(), Some("202501.0.0"));
        assert!(malo
            .to_json()
            .expect("serialize")
            .contains(r#""_version":"202501.0.0""#));
    }

    /// An inbound payload without `_version` must not gain one: absence is
    /// information, and `Default` must not leak into the deserialization path.
    #[test]
    fn absent_version_stays_absent() {
        let malo: Marktlokation =
            serde_json::from_str(r#"{"_typ":"MARKTLOKATION"}"#).expect("deserialize");
        assert_eq!(malo.version, None);
        assert!(!malo.to_json().expect("serialize").contains("_version"));
    }
}

/// Both directions, for every BO and COM: `python/types.json` holds one document
/// of each with every field filled, written by BO4E-python.
///
/// Everything in it is known here, and writing it again gives the same document,
/// so BO4E-python reads what this crate writes. `just compat-python` has it do so.
#[cfg(all(feature = "json", feature = "time", feature = "decimal"))]
#[test]
fn every_python_type_is_read_and_written_alike() {
    use rubo4e::current;
    use rubo4e::json::{Bo4eJsonExt as _, JsonOptions};
    use serde_json::{Map, Value};

    /// `null` and absent mean the same; BO4E-python writes every `null`.
    fn without_nulls(value: Value) -> Value {
        match value {
            Value::Object(map) => map
                .into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, without_nulls(v)))
                .collect(),
            Value::Array(items) => items.into_iter().map(without_nulls).collect(),
            other => other,
        }
    }

    let strict = JsonOptions::new()
        .deny_unknown_fields(true)
        .deny_unknown_values(true);
    let mut python: Map<String, Value> =
        serde_json::from_str(include_str!("compat/python/types.json")).unwrap();
    let mut written = Map::new();
    macro_rules! round_trip {
        ($($name:ident)+) => {$(
            let name = stringify!($name);
            let document = python.remove(name).expect(name);
            let read = current::$name::from_json_with(&document.to_string(), &strict)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let own: Value = serde_json::from_str(&read.to_json().unwrap()).unwrap();
            assert_eq!(without_nulls(own.clone()), without_nulls(document), "{name}");
            written.insert(name.to_owned(), own);
        )+};
    }
    round_trip! {
        Adresse Angebot Angebotsposition Angebotsteil Angebotsvariante AufAbschlag
        Ausschreibung Ausschreibungsdetail Ausschreibungslos Betrag Bilanzierung
        Buendelvertrag Dienstleistung EinheitsPreisposition Energieherkunft Energiemenge
        Energiemix Fremdkosten Fremdkostenblock Fremdkostenposition Geokoordinaten Geraet
        Geschaeftspartner Katasteradresse Konfigurationsprodukt Kontaktweg Konzessionsabgabe
        Kosten Kostenblock Kostenposition Lastgang Lastprofil LastvariablePreisposition
        Lokationszuordnung MarktgebietInfo Marktlokation Marktteilnehmer Menge Messlokation
        Messwert Netzlokation Person Preis Preisblatt PreisblattDienstleistung
        PreisblattHardware PreisblattKonzessionsabgabe PreisblattMessung
        PreisblattNetznutzung Preisgarantie Preisposition Preisstaffel Rechnung
        Rechnungsposition Region Regionsoperation Regionspreis Regionszeitscheibe
        RelativePreisposition Sigmoidparameter Standorteigenschaften
        StandorteigenschaftenGas StandorteigenschaftenStrom SteuerbareRessource Steuerbetrag
        Tagesparameter Tarif Tarifberechnungsparameter Tarifeinschraenkung Tarifinfo
        Tarifkosten Tarifpreis Tarifpreisblatt Tarifpreisposition Tarifpreiszeitscheibe
        TechnischeRessource Umschaltzeit Unterschrift Vertrag Vertragskonditionen
        Vertragsteil VerwendungszweckProMarktrolle Vorauszahlung Zaehler Zaehlwerk
        Zaehlzeitdefinition Zaehlzeitregister Zaehlzeitsaison Zaehlzeittagtyp
        Zahlungsinformation Zeitraum Zeitreihe Zeitreihenwert ZeitvariablePreisposition
        ZusatzAttribut Zustaendigkeit
    }
    assert!(python.is_empty(), "not covered: {:?}", python.keys());

    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("types.json");
    std::fs::write(path, Value::Object(written).to_string()).unwrap();
}
