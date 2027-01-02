//! Integration tests for `#[cfg(feature = "validate")]` functionality.
//!
//! Run with:
//! ```text
//! cargo test --test validation --features validate,versioned,time,decimal
//! ```

#[cfg(all(feature = "validate", feature = "versioned"))]
mod marktlokation_tests {
    use garde::Validate as _;
    use rubo4e::v202607::{Adresse, Geokoordinaten, Katasteradresse, Marktlokation};

    fn base() -> Marktlokation {
        Marktlokation::default()
    }

    #[test]
    fn one_ortsangabe_is_fine() {
        let mut m = base();
        m.lokationsadresse = Some(Adresse::default());
        assert!(m.validate().is_ok());
    }

    /// BO4E states mutual exclusivity, not presence: no `required` array, no
    /// `oneOf`, all three properties default to `null`.
    ///
    /// BO4E has no reference type, so a location referenced from a `Rechnung`, a
    /// `Vertrag`, or an `Angebot` is a full `Marktlokation` carrying little more
    /// than its ID — which makes the empty case the common one.
    #[test]
    fn no_ortsangabe_at_all_is_fine() {
        assert!(
            base().validate().is_ok(),
            "a Marktlokation with no Ortsangabe conforms — BO4E marks none of \
             the three required"
        );

        let referenced = Marktlokation {
            marktlokations_id: Some(
                rubo4e::identifiers::MaloId::new("51238696781").expect("valid"),
            ),
            ..Default::default()
        };
        assert!(
            referenced.validate().is_ok(),
            "an ID-only reference conforms"
        );
    }

    /// Two is what the rule is actually about: they would disagree about where
    /// the location is.
    #[test]
    fn two_ortsangaben_conflict() {
        let mut m = base();
        m.lokationsadresse = Some(Adresse::default());
        m.geoadresse = Some(Geokoordinaten::default());

        let report = m.validate().expect_err("two Ortsangaben must conflict");
        let text = report.to_string();
        assert!(
            text.contains("lokationsadresse") && text.contains("geoadresse"),
            "the message must name which two are set: {text}"
        );
        assert!(
            !text.contains("katasterinformation"),
            "…and must not name the one that is not: {text}"
        );
    }

    /// All three is a conflict too, and every one of them is named.
    #[test]
    fn three_ortsangaben_conflict() {
        let mut m = base();
        m.lokationsadresse = Some(Adresse::default());
        m.geoadresse = Some(Geokoordinaten::default());
        m.katasterinformation = Some(Katasteradresse::default());

        let text = m.validate().expect_err("three must conflict").to_string();
        for field in ["lokationsadresse", "geoadresse", "katasterinformation"] {
            assert!(text.contains(field), "{field} missing from: {text}");
        }
    }

    #[test]
    fn kataster_alone_is_fine() {
        let mut m = base();
        m.katasterinformation = Some(Katasteradresse::default());
        assert!(m.validate().is_ok());
    }

    #[cfg(feature = "json")]
    #[test]
    fn golden_payload_with_lokationsadresse_validates_ok() {
        // Deserialize a realistic Marktlokation JSON payload that has
        // `lokationsadresse` set and confirm that validate() returns Ok.
        let json = r#"{
            "lokationsadresse": {
                "strasse": "Musterstraße",
                "hausnummer": "1",
                "postleitzahl": "12345",
                "ort": "Berlin",
                "landescode": "DE"
            }
        }"#;
        let m: Marktlokation = serde_json::from_str(json).expect("deserialize failed");
        assert!(
            m.lokationsadresse.is_some(),
            "lokationsadresse should be set"
        );
        assert!(m.geoadresse.is_none());
        assert!(m.katasterinformation.is_none());
        assert!(
            m.validate().is_ok(),
            "validate() should be Ok with lokationsadresse set"
        );
    }
}

#[cfg(all(feature = "validate", feature = "versioned"))]
mod messlokation_tests {
    use garde::Validate as _;
    use rubo4e::v202607::{Adresse, Geokoordinaten, Messlokation};

    #[test]
    fn one_ortsangabe_is_fine() {
        let m = Messlokation {
            messadresse: Some(Adresse::default()),
            ..Default::default()
        };
        assert!(m.validate().is_ok());
    }

    /// The schema's own description of `messadresse` reads *"Nur angeben, wenn
    /// diese von der Adresse der Marktlokation abweicht."* A Messlokation whose
    /// address matches its Marktlokation is **supposed** to carry none, so
    /// rejecting the empty case rejected the documented common case.
    #[test]
    fn no_ortsangabe_at_all_is_fine() {
        assert!(
            Messlokation::default().validate().is_ok(),
            "the schema tells senders to omit messadresse when it matches the \
             Marktlokation's — that cannot then be a violation"
        );
    }

    #[test]
    fn two_ortsangaben_conflict() {
        let m = Messlokation {
            messadresse: Some(Adresse::default()),
            geoadresse: Some(Geokoordinaten::default()),
            ..Default::default()
        };
        let text = m.validate().expect_err("two must conflict").to_string();
        assert!(
            text.contains("messadresse") && text.contains("geoadresse"),
            "the message must name which two are set: {text}"
        );
    }
}

#[cfg(all(feature = "validate", feature = "versioned", feature = "time"))]
mod vertrag_tests {
    use garde::Validate as _;
    use rubo4e::v202607::Vertrag;
    use time::OffsetDateTime;

    #[test]
    fn valid_date_range_ok() {
        let v = Vertrag {
            vertragsbeginn: Some(OffsetDateTime::from_unix_timestamp(0).unwrap()),
            vertragsende: Some(OffsetDateTime::from_unix_timestamp(3600).unwrap()),
            ..Default::default()
        };
        assert!(v.validate().is_ok());
    }

    #[test]
    fn inverted_date_range_fails() {
        let v = Vertrag {
            vertragsbeginn: Some(OffsetDateTime::from_unix_timestamp(3600).unwrap()),
            vertragsende: Some(OffsetDateTime::from_unix_timestamp(0).unwrap()),
            ..Default::default()
        };
        assert!(v.validate().is_err());
    }

    #[test]
    fn one_date_missing_ok() {
        let v = Vertrag {
            vertragsbeginn: Some(OffsetDateTime::from_unix_timestamp(0).unwrap()),
            // vertragsende = None → no constraint
            ..Default::default()
        };
        assert!(v.validate().is_ok());
    }
}

#[cfg(all(feature = "validate", feature = "versioned", feature = "decimal"))]
mod rechnung_tests {
    use garde::Validate as _;
    use rubo4e::v202607::{Betrag, Rechnung};
    use rust_decimal::prelude::FromStr as _;
    use rust_decimal::Decimal;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn betrag(wert: Decimal) -> Option<Betrag> {
        Some(Betrag {
            wert: Some(wert),
            ..Default::default()
        })
    }

    #[test]
    fn balanced_invoice_ok() {
        let r = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            gesamtbrutto: betrag(dec("119.00")),
            ..Default::default()
        };
        assert!(r.validate().is_ok());
    }

    #[test]
    fn netto_steuer_mismatch_fails() {
        let r = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            gesamtbrutto: betrag(dec("120.00")), // off by 1
            ..Default::default()
        };
        assert!(r.validate().is_err());
    }

    /// Two of the three totals is a *quality* judgement, not a conformance one:
    /// BO4E marks none of the three `required` and says nothing about stating
    /// them together, so `.validate()` must stay silent about it.
    #[test]
    fn two_of_three_totals_conforms_but_fails_the_quality_check() {
        use rubo4e::validation::current::quality;

        let r = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            ..Default::default()
        };
        assert!(
            r.validate().is_ok(),
            "BO4E requires none of the three totals — this conforms"
        );

        let text = quality::rechnung_totals_are_complete(&r)
            .expect_err("the opt-in house rule does flag it")
            .to_string();
        assert!(
            text.contains("gesamtbrutto"),
            "the message must name the derivable total: {text}"
        );
    }

    /// …and the quality check is silent on the shapes it has nothing to say
    /// about: all three stated, or fewer than two.
    #[test]
    fn the_completeness_check_only_fires_on_exactly_two() {
        use rubo4e::validation::current::quality;

        let all_three = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            gesamtbrutto: betrag(dec("119.00")),
            ..Default::default()
        };
        assert!(quality::rechnung_totals_are_complete(&all_three).is_ok());

        let gross_only = Rechnung {
            gesamtbrutto: betrag(dec("119.00")),
            ..Default::default()
        };
        assert!(
            quality::rechnung_totals_are_complete(&gross_only).is_ok(),
            "an invoice may legitimately state only a gross total"
        );

        assert!(quality::rechnung_totals_are_complete(&Rechnung::default()).is_ok());
    }

    /// `zuZahlen` is deliberately unchecked: the equation its schema names
    /// references a `rabattBrutto` field v202607 does not have, and deriving it
    /// from the **net** discount instead is off by the VAT on that discount.
    /// This invoice was rejected by that derived rule, and is perfectly valid.
    #[test]
    fn net_discount_does_not_constrain_zu_zahlen() {
        let r = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            gesamtbrutto: betrag(dec("119.00")),
            rabatt_netto: betrag(dec("10.00")),
            // 119 − (10 net + 1.90 VAT on the discount) = 107.10.
            zu_zahlen: betrag(dec("107.10")),
            ..Default::default()
        };
        assert!(
            r.validate().is_ok(),
            "a correctly discounted invoice must not be rejected: {:?}",
            r.validate().unwrap_err()
        );
    }

    #[test]
    fn zu_zahlen_after_advance_payment_ok() {
        use rubo4e::v202607::Vorauszahlung;
        let r = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            gesamtbrutto: betrag(dec("119.00")),
            vorauszahlungen: Some(vec![Vorauszahlung {
                betrag: betrag(dec("20.00")),
                ..Default::default()
            }]),
            zu_zahlen: betrag(dec("99.00")),
            ..Default::default()
        };
        assert!(r.validate().is_ok());
    }

    // ── steuerbetraege must sum to gesamtsteuer ──────────────────────────────

    #[test]
    fn tax_lines_summing_to_total_ok() {
        use rubo4e::v202607::Steuerbetrag;
        let r = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            gesamtbrutto: betrag(dec("119.00")),
            steuerbetraege: Some(vec![
                Steuerbetrag {
                    steuerwert: Some(dec("11.40")),
                    ..Default::default()
                },
                Steuerbetrag {
                    steuerwert: Some(dec("7.60")),
                    ..Default::default()
                },
            ]),
            ..Default::default()
        };
        assert!(r.validate().is_ok());
    }

    #[test]
    fn tax_lines_not_summing_to_total_fails() {
        use rubo4e::v202607::Steuerbetrag;
        let r = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            gesamtbrutto: betrag(dec("119.00")),
            steuerbetraege: Some(vec![Steuerbetrag {
                steuerwert: Some(dec("18.00")),
                ..Default::default()
            }]),
            ..Default::default()
        };
        let err = r.validate().unwrap_err().to_string();
        assert!(err.contains("steuerbetraege"), "unexpected error: {err}");
    }

    /// A tax list with an unstated `steuerwert` is incomplete, not inconsistent —
    /// summing the rest would report a mismatch that is not there.
    #[test]
    fn tax_lines_with_missing_amounts_are_skipped() {
        use rubo4e::v202607::Steuerbetrag;
        let r = Rechnung {
            gesamtnetto: betrag(dec("100.00")),
            gesamtsteuer: betrag(dec("19.00")),
            gesamtbrutto: betrag(dec("119.00")),
            steuerbetraege: Some(vec![
                Steuerbetrag {
                    steuerwert: Some(dec("11.40")),
                    ..Default::default()
                },
                Steuerbetrag::default(),
            ]),
            ..Default::default()
        };
        assert!(r.validate().is_ok());
    }
}

/// `Kostenposition` line-total arithmetic: the product must round to the stated
/// amount at its own scale, and time-proportional positions are out of scope.
#[cfg(all(
    feature = "validate",
    feature = "versioned",
    feature = "decimal",
    feature = "time"
))]
mod kostenposition_tests {
    use garde::Validate as _;
    use rubo4e::v202607::{Kostenposition, Menge, Preis};
    use rust_decimal::Decimal;
    use std::str::FromStr as _;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn position(einzelpreis: &str, menge: &str, betrag: &str) -> Kostenposition {
        Kostenposition {
            einzelpreis: Some(Preis {
                wert: Some(dec(einzelpreis)),
                einheit: Some(rubo4e::v202607::Waehrungseinheit::Eur),
                ..Default::default()
            }),
            menge: Some(Menge {
                wert: Some(dec(menge)),
                ..Default::default()
            }),
            betrag_kostenposition: Some(rubo4e::v202607::Betrag {
                wert: Some(dec(betrag)),
                ..Default::default()
            }),
            ..Default::default()
        }
    }

    #[test]
    fn exact_product_ok() {
        assert!(position("2.00", "3", "6.00").validate().is_ok());
    }

    /// The case that mattered: a real unit price times a real consumption gives
    /// a product with more decimals than any invoice prints.
    #[test]
    fn product_rounded_to_the_stated_scale_ok() {
        // 0.2843 €/kWh × 3333 kWh = 947.5719 → printed as 947.57
        let p = position("0.2843", "3333", "947.57");
        assert!(
            p.validate().is_ok(),
            "rounding to the stated scale must be accepted: {:?}",
            p.validate().unwrap_err()
        );
    }

    #[test]
    fn genuinely_wrong_total_fails() {
        let err = position("0.2843", "3333", "900.00")
            .validate()
            .unwrap_err()
            .to_string();
        assert!(err.contains("betragKostenposition"), "unexpected: {err}");
    }

    /// The tolerance is half a unit in the amount's last stated place, which at
    /// `Decimal`'s maximum scale of 28 would ask for a scale of 29 — and
    /// `Decimal::new` **panics** on that rather than returning an error.
    ///
    /// A payload can carry a 28-scale amount, and this validator is what an
    /// ingest boundary runs on untrusted input, so it must return a verdict
    /// instead of taking the process down.
    #[test]
    fn an_amount_at_the_maximum_decimal_scale_does_not_panic() {
        let tiny = "0.0000000000000000000000000001"; // scale 28
        assert_eq!(dec(tiny).scale(), 28, "the fixture must sit at the ceiling");

        // 1 × that amount is exactly that amount: still accepted.
        assert!(position("1", tiny, tiny).validate().is_ok());

        // …and a genuinely wrong total at that scale is still a failure, not a
        // crash — at scale 28 there is no room for a tolerance, so the
        // comparison is exact.
        assert!(position("2", tiny, tiny).validate().is_err());
    }

    /// A time-proportional position is computed by the schema's other formula,
    /// which needs a day count this COM does not carry — so it is not measured
    /// against the product formula at all.
    #[test]
    fn time_proportional_position_is_not_checked() {
        let mut p = position("55.00", "1", "13.75"); // a quarter of a yearly rate
        p.zeitmenge = Some(Menge {
            wert: Some(dec("3")),
            ..Default::default()
        });
        assert!(p.validate().is_ok());
    }
}

/// Validation descends into nested BO/COM values, so `Validated<T>` is a proof
/// about the whole tree rather than only about `T`'s own fields.
#[cfg(all(feature = "validate", feature = "versioned"))]
mod recursion_tests {
    use garde::Validate as _;
    use rubo4e::v202607::*;

    /// A `Zeitraum` with no temporal field at all is invalid standalone, and
    /// must stay invalid when it hangs off an invoice.
    #[test]
    fn a_nested_zeitraum_is_checked() {
        assert!(Zeitraum::default().validate().is_err(), "standalone");

        let r = Rechnung {
            rechnungsperiode: Some(Zeitraum::default()),
            ..Default::default()
        };
        let report = r
            .validate()
            .expect_err("an empty Zeitraum must invalidate the Rechnung carrying it");
        let text = report.to_string();
        assert!(
            text.contains("rechnungsperiode"),
            "the path must name the field it came from: {text}"
        );
    }

    /// Two levels down, through a `Vec` at each — the shape a real cost
    /// breakdown has.
    #[test]
    #[cfg(feature = "decimal")]
    fn a_position_two_levels_down_is_checked() {
        use rust_decimal::Decimal;

        let wrong = Kostenposition {
            einzelpreis: Some(Preis {
                wert: Some(Decimal::from(2)),
                einheit: Some(rubo4e::current::Waehrungseinheit::Eur),
                ..Default::default()
            }),
            menge: Some(Menge {
                wert: Some(Decimal::from(3)),
                ..Default::default()
            }),
            betrag_kostenposition: Some(Betrag {
                wert: Some(Decimal::from(999)), // 2 × 3 is not 999
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(wrong.validate().is_err(), "standalone");

        let kosten = Kosten {
            kostenbloecke: Some(vec![Kostenblock {
                kostenpositionen: Some(vec![wrong]),
                ..Default::default()
            }]),
            ..Default::default()
        };
        let text = kosten
            .validate()
            .expect_err("a wrong line total must invalidate the Kosten carrying it")
            .to_string();
        assert!(
            text.contains("kostenbloecke[0].kostenpositionen[0]"),
            "the report must locate the offending position: {text}"
        );
    }

    /// A nested BO's own cross-field rules run wherever it sits.
    #[test]
    fn a_nested_bos_rules_are_checked() {
        use rubo4e::v202607::Geokoordinaten;

        let malo = Marktlokation {
            lokationsadresse: Some(Adresse::default()),
            ..Default::default()
        };
        assert!(malo.validate().is_ok(), "the outer value alone is valid");

        // …and one nested inside it carrying two conflicting Ortsangaben is not.
        let conflicting = Marktlokation {
            lokationsadresse: Some(Adresse::default()),
            geoadresse: Some(Geokoordinaten::default()),
            ..Default::default()
        };
        let outer = Marktlokation {
            lokationsadresse: Some(Adresse::default()),
            lokationszuordnungen: Some(vec![Box::new(Lokationszuordnung {
                marktlokationen: Some(vec![Box::new(conflicting)]),
                ..Default::default()
            })]),
            ..Default::default()
        };
        let text = outer
            .validate()
            .expect_err("the nested Marktlokation carries two Ortsangaben")
            .to_string();
        assert!(
            text.contains("lokationszuordnungen[0].marktlokationen[0]"),
            "the report must locate the nested value: {text}"
        );
    }

    /// An identifier below the top level is validated too. The newtypes reject
    /// at construction, so the decode is what enforces it — which is the path
    /// that actually matters for a payload.
    #[test]
    #[cfg(feature = "json")]
    fn a_nested_identifier_is_checked() {
        use rubo4e::json::Bo4eJsonExt;

        let ok = r#"{"lokationszuordnungen":[{"marktlokationen":[
            {"marktlokationsId":"51238696781"}]}]}"#;
        let m = Marktlokation::from_json(ok).expect("valid check digit");
        assert!(m.validate().is_ok());

        let bad = r#"{"lokationszuordnungen":[{"marktlokationen":[
            {"marktlokationsId":"51238696782"}]}]}"#;
        assert!(
            Marktlokation::from_json(bad).is_err(),
            "a nested identifier is validated on the way in"
        );
    }

    /// Recursion follows the data, so the depth it can reach is bounded by the
    /// parser's nesting cap. The deepest payload a reader accepts must not blow
    /// the stack on the way back through it.
    #[test]
    #[cfg(feature = "json")]
    fn the_deepest_accepted_payload_does_not_overflow_the_stack() {
        use rubo4e::json::Bo4eJsonExt;

        // Each Marktlokation → lokationszuordnungen[0] → marktlokationen[0] is
        // two object levels plus two array levels, so 15 links are 62 levels of the
        // 64 the reader accepts.
        let mut body = String::from(r#"{"lokationsadresse":{"ort":"Bremen"}}"#);
        for _ in 0..15 {
            body = format!(
                r#"{{"lokationsadresse":{{"ort":"Bremen"}},"lokationszuordnungen":[{{"marktlokationen":[{body}]}}]}}"#
            );
        }

        let m = Marktlokation::from_json(&body).expect("within the depth cap");
        assert!(
            m.validate().is_ok(),
            "{:?}",
            m.validate().err().map(|e| e.to_string())
        );
    }

    /// The golden corpus must still validate — recursion must not have made a
    /// real-world payload fail.
    #[test]
    #[cfg(feature = "json")]
    fn the_golden_marktlokation_still_validates() {
        use rubo4e::json::Bo4eJsonExt;

        let body = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/golden/marktlokation_typical.json"),
        )
        .expect("golden payload");
        let malo = Marktlokation::from_json(&body).expect("valid BO4E payload");
        assert!(
            malo.validate().is_ok(),
            "a real payload must survive recursive validation: {:?}",
            malo.validate().unwrap_err().to_string()
        );
    }
}

#[cfg(all(feature = "validate", feature = "versioned"))]
mod report_errors_tests {
    use garde::Validate as _;
    use rubo4e::v202607::Marktlokation;
    use rubo4e::validation::report_errors;

    #[test]
    fn report_errors_returns_structured_failures() {
        use rubo4e::v202607::{Adresse, Geokoordinaten};

        // Two conflicting Ortsangaben → validation fails.
        let malo = Marktlokation {
            lokationsadresse: Some(Adresse::default()),
            geoadresse: Some(Geokoordinaten::default()),
            ..Default::default()
        };
        let report = malo
            .validate()
            .expect_err("two Ortsangaben should be invalid");
        let failures = report_errors(&report);
        assert!(
            !failures.is_empty(),
            "report_errors must return at least one failure for invalid Marktlokation"
        );
        // Each failure should have a non-empty message.
        // (Paths may be empty for root-level garde errors on the struct itself.)
        for f in &failures {
            assert!(!f.message.is_empty(), "failure message must not be empty");
        }
        // The failure must name the conflicting Ortsangaben, not just say "invalid".
        let combined: String = failures
            .iter()
            .map(|f| f.message.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            combined.contains("lokationsadresse") && combined.contains("geoadresse"),
            "the message should name which Ortsangaben conflict; got: {combined}"
        );
    }

    #[test]
    fn report_errors_empty_for_valid_type() {
        use rubo4e::v202607::Adresse;
        let malo = Marktlokation {
            lokationsadresse: Some(Adresse::default()),
            ..Default::default()
        };
        let failures = match malo.validate() {
            Ok(()) => vec![],
            Err(r) => report_errors(&r),
        };
        // An address set → the cross-field validator should pass.
        assert!(
            failures.is_empty(),
            "expected no failures for Marktlokation with address; got: {failures:?}"
        );
    }
}

// ── Zeitraum validation (date ordering) ─────────────────────────────────────

#[cfg(all(feature = "validate", feature = "versioned", feature = "time"))]
mod zeitraum_tests {
    use garde::Validate as _;
    use rubo4e::v202607::Zeitraum;
    use time::macros::date;

    fn zeitraum(start: Option<time::Date>, end: Option<time::Date>) -> Zeitraum {
        Zeitraum {
            startdatum: start,
            enddatum: end,
            ..Default::default()
        }
    }

    #[test]
    fn valid_closed_range_ok() {
        let z = zeitraum(Some(date!(2025 - 01 - 01)), Some(date!(2025 - 12 - 31)));
        assert!(z.validate().is_ok(), "closed range start < end must pass");
    }

    /// BO4E declares both dates **inclusive** and gives `'2025-01-01'` as the
    /// example for each, so `start == end` is a one-day period — valid, and the
    /// commonest shape in a daily-granularity payload.
    #[test]
    fn same_day_is_a_valid_one_day_period() {
        let z = zeitraum(Some(date!(2025 - 06 - 15)), Some(date!(2025 - 06 - 15)));
        assert!(
            z.validate().is_ok(),
            "start == end is a one-day period, not an empty one"
        );
    }

    #[test]
    fn inverted_range_fails() {
        let z = zeitraum(Some(date!(2025 - 12 - 31)), Some(date!(2025 - 01 - 01)));
        assert!(z.validate().is_err(), "end before start must be rejected");
    }

    #[test]
    fn only_start_ok() {
        // open-ended period (no enddatum) — validator only fires when both are present
        let z = zeitraum(Some(date!(2025 - 01 - 01)), None);
        assert!(z.validate().is_ok(), "open-ended period (no end) must pass");
    }

    #[test]
    fn only_end_ok() {
        let z = zeitraum(None, Some(date!(2025 - 12 - 31)));
        assert!(z.validate().is_ok(), "period with only end must pass");
    }

    #[test]
    fn all_absent_fails() {
        // A Zeitraum with NO temporal information is invalid by design.
        // The validator requires at least one of: dauer, startdatum/enddatum,
        // or startuhrzeit/enduhrzeit.
        let z = zeitraum(None, None);
        assert!(
            z.validate().is_err(),
            "empty Zeitraum (no temporal attributes at all) must fail validation"
        );
    }

    #[test]
    fn no_dates_but_dauer_ok() {
        // Zeitraum with only dauer (no start/end dates) passes the date-ordering
        // check, which only fires when BOTH startdatum and enddatum are present.
        let z = rubo4e::v202607::Zeitraum {
            dauer: Some("15".to_owned()),
            ..Default::default()
        };
        assert!(
            z.validate().is_ok(),
            "Zeitraum with only dauer must pass date-ordering check"
        );
    }

    #[test]
    fn error_message_contains_dates() {
        let z = zeitraum(Some(date!(2025 - 12 - 31)), Some(date!(2025 - 01 - 01)));
        let err = z.validate().expect_err("inverted range must fail");
        let msg = err.to_string();
        // The error message should include both boundary dates for diagnostics.
        assert!(
            msg.contains("2025"),
            "error message should include the year; got: {msg}"
        );
    }
}

// ── Convenience method tests ─────────────────────────────────────────────────

#[cfg(all(feature = "versioned", feature = "time"))]
mod convenience_tests {
    use rubo4e::v202607::{Rechnung, Zeitraum};
    use time::macros::date;

    fn closed_zeitraum() -> Zeitraum {
        Zeitraum {
            startdatum: Some(date!(2025 - 01 - 01)),
            enddatum: Some(date!(2025 - 12 - 31)),
            ..Default::default()
        }
    }

    fn open_zeitraum() -> Zeitraum {
        Zeitraum {
            startdatum: Some(date!(2025 - 01 - 01)),
            enddatum: None,
            ..Default::default()
        }
    }

    fn no_start_zeitraum() -> Zeitraum {
        Zeitraum {
            startdatum: None,
            enddatum: Some(date!(2025 - 12 - 31)),
            ..Default::default()
        }
    }

    // ── Zeitraum::as_inclusive_range ─────────────────────────────────────────
    //
    // BO4E declares both dates **inclusive**, so `closed_zeitraum()` is the whole
    // of 2025 and its `enddatum` is inside the period, not the first day after it.

    #[test]
    fn inclusive_range_both_present() {
        let r = closed_zeitraum()
            .as_inclusive_range()
            .expect("both dates present");
        assert_eq!(*r.start(), date!(2025 - 01 - 01));
        assert_eq!(*r.end(), date!(2025 - 12 - 31));
        assert!(r.contains(&date!(2025 - 12 - 31)), "the end date is inside");
    }

    #[test]
    fn inclusive_range_needs_both_bounds() {
        assert!(open_zeitraum().as_inclusive_range().is_none());
        assert!(no_start_zeitraum().as_inclusive_range().is_none());
    }

    // ── Zeitraum::bounds ─────────────────────────────────────────────────────

    #[test]
    fn bounds_reports_each_side_independently() {
        assert_eq!(
            closed_zeitraum().bounds(),
            (Some(date!(2025 - 01 - 01)), Some(date!(2025 - 12 - 31)))
        );
        assert_eq!(
            open_zeitraum().bounds(),
            (Some(date!(2025 - 01 - 01)), None)
        );
        assert_eq!(
            no_start_zeitraum().bounds(),
            (None, Some(date!(2025 - 12 - 31)))
        );
        assert_eq!(Zeitraum::default().bounds(), (None, None));
    }

    // ── Zeitraum::contains ───────────────────────────────────────────────────

    /// `enddatum` is **inclusive** per the schema, so the last day of a period
    /// is inside it. Reading it exclusively drops a day from every billing
    /// period and every price-sheet validity.
    #[test]
    fn contains_includes_both_boundaries() {
        let z = closed_zeitraum();
        assert!(z.contains(date!(2025 - 01 - 01)), "startdatum is inside");
        assert!(z.contains(date!(2025 - 07 - 01)));
        assert!(z.contains(date!(2025 - 12 - 31)), "enddatum is inside");

        assert!(!z.contains(date!(2024 - 12 - 31)));
        assert!(!z.contains(date!(2026 - 01 - 01)));
    }

    /// BO4E gives `'2025-01-01'` as the example for *both* dates, so a one-day
    /// period is `start == end`.
    #[test]
    fn a_single_day_period_contains_its_one_day() {
        let one_day = Zeitraum {
            startdatum: Some(date!(2025 - 03 - 15)),
            enddatum: Some(date!(2025 - 03 - 15)),
            ..Default::default()
        };
        assert!(one_day.contains(date!(2025 - 03 - 15)));
        assert!(!one_day.contains(date!(2025 - 03 - 14)));
        assert!(!one_day.contains(date!(2025 - 03 - 16)));
        assert_eq!(one_day.whole_days(), Some(1));

        // …and it must validate: the ordering rule is `<=`, not `<`.
        #[cfg(feature = "validate")]
        {
            use garde::Validate as _;
            assert!(one_day.validate().is_ok(), "a one-day period is valid BO4E");
        }
    }

    #[test]
    fn an_absent_boundary_is_unbounded_on_that_side() {
        assert!(open_zeitraum().contains(date!(2099 - 12 - 31)));
        assert!(!open_zeitraum().contains(date!(2024 - 12 - 31)));

        assert!(no_start_zeitraum().contains(date!(1900 - 01 - 01)));
        assert!(!no_start_zeitraum().contains(date!(2026 - 01 - 01)));
    }

    // ── Zeitraum::whole_days ─────────────────────────────────────────────────

    #[test]
    fn whole_days_counts_both_boundaries() {
        // January 2026: 31 days, not 30 and not 32.
        let january = Zeitraum {
            startdatum: Some(date!(2026 - 01 - 01)),
            enddatum: Some(date!(2026 - 01 - 31)),
            ..Default::default()
        };
        assert_eq!(january.whole_days(), Some(31));

        // A full non-leap year.
        assert_eq!(closed_zeitraum().whole_days(), Some(365));

        // A leap year.
        let leap = Zeitraum {
            startdatum: Some(date!(2024 - 01 - 01)),
            enddatum: Some(date!(2024 - 12 - 31)),
            ..Default::default()
        };
        assert_eq!(leap.whole_days(), Some(366));
    }

    #[test]
    fn whole_days_needs_both_bounds() {
        assert_eq!(open_zeitraum().whole_days(), None);
        assert_eq!(no_start_zeitraum().whole_days(), None);
    }

    // ── Rechnung::billing_period ─────────────────────────────────────────────

    #[test]
    fn billing_period_with_full_period() {
        let r = Rechnung {
            rechnungsperiode: Some(closed_zeitraum()),
            ..Default::default()
        };
        let period = r.billing_period().expect("both dates present");
        assert_eq!(*period.start(), date!(2025 - 01 - 01));
        assert_eq!(*period.end(), date!(2025 - 12 - 31));
        assert!(
            period.contains(&date!(2025 - 12 - 31)),
            "the last day of the period is billed"
        );
    }

    #[test]
    fn billing_period_no_periode_returns_none() {
        let r = Rechnung {
            rechnungsperiode: None,
            ..Default::default()
        };
        assert!(r.billing_period().is_none());
    }

    #[test]
    fn billing_period_open_ended_returns_none() {
        let r = Rechnung {
            rechnungsperiode: Some(open_zeitraum()),
            ..Default::default()
        };
        assert!(r.billing_period().is_none());
    }
}

/// `Validated<T>` validates on the way *in*, so a handler can take one as its
/// request body and cannot forget the check.
#[cfg(all(feature = "validate", feature = "versioned", feature = "json"))]
mod validated_deserialize_tests {
    use rubo4e::current::{Adresse, Marktlokation};
    use rubo4e::validation::Validated;

    #[test]
    fn a_valid_payload_decodes() {
        let body = r#"{"marktlokationsId":"51238696781","lokationsadresse":{"ort":"Bremen"}}"#;
        let malo: Validated<Marktlokation> = serde_json::from_str(body).expect("valid");
        assert_eq!(
            malo.lokationsadresse
                .as_ref()
                .and_then(|a| a.ort.as_deref()),
            Some("Bremen")
        );
    }

    /// The rule this exists for: an invalid value must not produce a
    /// `Validated<T>` at all.
    #[test]
    fn an_invalid_payload_does_not_decode() {
        // Two conflicting Ortsangaben.
        let body = r#"{"lokationsadresse":{"ort":"Bremen"},"geoadresse":{"breitengrad":"53.1"}}"#;
        assert!(
            serde_json::from_str::<Marktlokation>(body).is_ok(),
            "plain T still decodes — the serde path stays lenient"
        );

        let err = serde_json::from_str::<Validated<Marktlokation>>(body)
            .expect_err("the wrapper must refuse it");
        assert!(
            err.to_string().contains("Ortsangabe"),
            "the garde report must reach the deserializer error: {err}"
        );
    }

    /// An ID-only reference is the common shape, so it must decode.
    #[test]
    fn an_id_only_reference_decodes() {
        let body = r#"{"marktlokationsId":"51238696781"}"#;
        let malo: Validated<Marktlokation> =
            serde_json::from_str(body).expect("a referenced location carries only its ID");
        assert!(malo.lokationsadresse.is_none());
    }

    /// Nested rules apply too — the check is the same recursive one
    /// `Validated::new` runs.
    #[test]
    fn a_nested_violation_is_refused() {
        let body = r#"{
            "marktlokationsId":"51238696781",
            "lokationsadresse":{"ort":"Bremen"},
            "lokationszuordnungen":[{"marktlokationen":[
                {"lokationsadresse":{"ort":"Bremen"},"geoadresse":{"breitengrad":"53.1"}}]}]
        }"#;
        // The nested Marktlokation carries two Ortsangaben.
        assert!(serde_json::from_str::<Validated<Marktlokation>>(body).is_err());
    }

    /// Round-trip: `Serialize` is transparent, so a `Validated<T>` re-encodes to
    /// the same bytes `T` would.
    #[test]
    fn serialization_is_transparent() {
        let malo = Marktlokation {
            lokationsadresse: Some(Adresse {
                ort: Some("Bremen".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let wrapped = Validated::new(malo.clone()).expect("valid");
        assert_eq!(
            serde_json::to_string(&wrapped).unwrap(),
            serde_json::to_string(&malo).unwrap()
        );
    }
}

/// `rubo4e::validation::current` must resolve to the same series as
/// `rubo4e::current`, and expose the same items as the versioned module.
///
/// Downstream code imports validators from `current` for the same reason it
/// imports types from there — so no file names a schema version and a CI guard
/// grepping for `rubo4e::v202607` stays clean. That only holds if the two
/// aliases advance together.
#[cfg(all(feature = "validate", feature = "versioned"))]
mod current_alias_tests {
    use rubo4e::current::Zeitraum;
    use rubo4e::validation::{current, v202607};

    /// Function pointers compare equal only when they are the same function, so
    /// this proves the alias resolves to the versioned module rather than to a
    /// copy that could drift.
    #[test]
    fn current_is_the_versioned_module() {
        type Check<T> = fn(&T, &()) -> Result<(), garde::Error>;

        let via_current: Check<Zeitraum> = current::validate_zeitraum;
        let via_version: Check<Zeitraum> = v202607::validate_zeitraum;
        assert!(std::ptr::fn_addr_eq(via_current, via_version));

        let quality_current: fn(&rubo4e::current::Rechnung) -> Result<(), garde::Error> =
            current::quality::rechnung_totals_are_complete;
        let quality_version: fn(&rubo4e::current::Rechnung) -> Result<(), garde::Error> =
            v202607::quality::rechnung_totals_are_complete;
        assert!(std::ptr::fn_addr_eq(quality_current, quality_version));
    }
}

/// One conforming and one contradicting document per rule, as JSON, because
/// that is how they arrive.
#[cfg(all(
    feature = "validate",
    feature = "versioned",
    feature = "json",
    feature = "time",
    feature = "decimal"
))]
mod rules {
    use garde::Validate;
    use rubo4e::current::*;
    use rubo4e::validation::{current::quality, report_errors};
    use serde::de::DeserializeOwned;

    fn failures<T: DeserializeOwned + Validate<Context = ()>>(json: &str) -> Vec<String> {
        let value: T = serde_json::from_str(json).unwrap();
        match value.validate() {
            Ok(()) => Vec::new(),
            Err(report) => report_errors(&report)
                .into_iter()
                .map(|f| format!("{}: {}", f.path, f.message))
                .collect(),
        }
    }

    #[track_caller]
    fn conforms<T: DeserializeOwned + Validate<Context = ()>>(json: &str) {
        assert_eq!(failures::<T>(json), Vec::<String>::new(), "{json}");
    }

    #[track_caller]
    fn contradicts<T: DeserializeOwned + Validate<Context = ()>>(json: &str, expected: &str) {
        let found = failures::<T>(json);
        assert!(
            found.len() == 1 && found[0].contains(expected),
            "{json}: {found:?}"
        );
    }

    const MAX: &str = "79228162514264337593543950335";

    #[test]
    fn amounts_at_the_end_of_the_range_are_failures_not_panics() {
        contradicts::<Rechnung>(
            &format!(
                r#"{{"gesamtnetto":{{"wert":"{MAX}"}},"gesamtsteuer":{{"wert":"{MAX}"}},"gesamtbrutto":{{"wert":"1"}}}}"#
            ),
            "overflow",
        );
        contradicts::<Rechnung>(
            &format!(
                r#"{{"gesamtnetto":{{"wert":"{MAX}"}},"gesamtsteuer":{{"wert":"0"}},"gesamtbrutto":{{"wert":"-{MAX}"}}}}"#
            ),
            "sum to",
        );
        for (menge, betrag) in [("1", format!("-{MAX}")), (MAX, "1".into())] {
            let json = format!(
                r#"{{"einzelpreis":{{"wert":"{MAX}","einheit":"EUR"}},"menge":{{"wert":"{menge}"}},"betragKostenposition":{{"wert":"{betrag}"}}}}"#
            );
            assert_eq!(failures::<Kostenposition>(&json).len(), 1, "{json}");
        }
    }

    /// `Kostenblock.kostenpositionen`: "3.660 kWh, 5,8200 ct/kWh, 213,01 €".
    fn position(preis: &str, einheit: &str, bezug: &str, betrag: &str) -> String {
        format!(
            r#"{{"einzelpreis":{{"wert":"{preis}","einheit":"{einheit}","bezugswert":"{bezug}"}},
                "menge":{{"wert":"3660","einheit":"KWH"}},
                "betragKostenposition":{{"wert":"{betrag}","waehrung":"EUR"}}}}"#
        )
    }

    #[test]
    fn the_schemas_own_price_example_conforms() {
        conforms::<Kostenposition>(&position("5.8200", "CT", "KWH", "213.01"));
        conforms::<Fremdkostenposition>(&position("5.8200", "CT", "KWH", "213.01"));
        conforms::<Kostenposition>(&position("5.8200", "CT", "KWH", "213.0100"));
        contradicts::<Kostenposition>(&position("5.8200", "CT", "KWH", "21301.20"), "price");
        contradicts::<Fremdkostenposition>(&position("5.8200", "CT", "KWH", "21301.20"), "price");
    }

    #[test]
    fn the_quantity_is_converted_into_the_reference_unit() {
        conforms::<Kostenposition>(&position("58.20", "EUR", "MWH", "213.01"));
        contradicts::<Kostenposition>(&position("58.20", "EUR", "MWH", "213012"), "price");
    }

    #[test]
    fn a_product_the_units_leave_open_is_not_checked() {
        conforms::<Kostenposition>(&position("58.20", "EUR", "KW", "1"));
        conforms::<Kostenposition>(
            r#"{"einzelpreis":{"wert":"2"},"menge":{"wert":"2"},"betragKostenposition":{"wert":"1"}}"#,
        );
        conforms::<Kostenposition>(
            r#"{"einzelpreis":{"wert":"2","einheit":"EUR"},"menge":{"wert":"2"},
                "betragKostenposition":{"wert":"5","waehrung":"CHF"}}"#,
        );
    }

    #[test]
    fn a_price_per_year_times_a_year() {
        let json = |b: &str| {
            format!(
                r#"{{"positionspreis":{{"wert":"55","einheit":"EUR","bezugswert":"JAHR"}},
                    "positionsmenge":{{"wert":"6","einheit":"MONAT"}},"positionskosten":{{"wert":"{b}"}}}}"#
            )
        };
        conforms::<Angebotsposition>(&json("27.50"));
        contradicts::<Angebotsposition>(&json("330"), "positionskosten");
    }

    #[test]
    fn invoice_positions_are_products_unless_they_are_time_based() {
        let json = |time: &str| {
            format!(
                r#"{{"einzelpreis":{{"wert":"12.60","einheit":"EUR"}},"positionsMenge":{{"wert":"120"}},
                    {time} "gesamtpreis":{{"wert":"378"}}}}"#
            )
        };
        contradicts::<Rechnungsposition>(&json(""), "gesamtpreis");
        conforms::<Rechnungsposition>(&json(
            r#""zeitbezogeneMenge":{"wert":"3","einheit":"MONAT"},"#,
        ));
        conforms::<Rechnungsposition>(&json(r#""zeiteinheit":"JAHR","#));
    }

    #[test]
    fn totals_are_compared_at_the_precision_they_state() {
        let json = |b: &str| {
            format!(
                r#"{{"gesamtnetto":{{"wert":"10.004"}},"gesamtsteuer":{{"wert":"1.901"}},"gesamtbrutto":{{"wert":"{b}"}}}}"#
            )
        };
        conforms::<Rechnung>(&json("11.91"));
        conforms::<Rechnung>(&json("11.905"));
        contradicts::<Rechnung>(&json("11.92"), "gesamtbrutto");
        // Trailing zeros are formatting: `11.910` is the same number as `11.91`.
        conforms::<Rechnung>(&json("11.910"));
        contradicts::<Rechnung>(&json("11.906"), "gesamtbrutto");
    }

    /// `300` is how `300.00` arrives as a JSON number. It states no rounding to
    /// the euro, so the sum has to match to the cent.
    #[test]
    fn a_total_is_held_to_the_minor_unit_of_its_currency() {
        let sum = |netto: &str, brutto: &str, code: &str| {
            format!(
                r#"{{"gesamtnetto":{{"wert":{netto}{code}}},"gesamtsteuer":{{"wert":0{code}}},
                    "gesamtbrutto":{{"wert":{brutto}{code}}}}}"#
            )
        };
        let eur = r#","waehrung":"EUR""#;
        for code in [eur, "", r#","waehrung":"NEU""#] {
            contradicts::<Rechnung>(&sum("299.60", "300", code), "gesamtbrutto");
            contradicts::<Rechnung>(&sum("299.60", "300.00", code), "gesamtbrutto");
            contradicts::<Rechnung>(&sum("300.46", "300.5", code), "gesamtbrutto");
            conforms::<Rechnung>(&sum("300", "300.00", code));
            conforms::<Rechnung>(&sum("299.996", "300", code));
        }
        conforms::<Rechnung>(&sum("299.6", "300", r#","waehrung":"JPY""#));
        contradicts::<Rechnung>(
            &sum("1.234", "1.23", r#","waehrung":"KWD""#),
            "gesamtbrutto",
        );

        contradicts::<Kostenposition>(
            r#"{"einzelpreis":{"wert":299.6,"einheit":"EUR"},"menge":{"wert":1},
                "betragKostenposition":{"wert":300,"waehrung":"EUR"}}"#,
            "betragKostenposition",
        );
        let netto: Rechnung = serde_json::from_str(
            r#"{"gesamtnetto":{"wert":300,"waehrung":"EUR"},
                "rechnungspositionen":[{"gesamtpreis":{"wert":299.6,"waehrung":"EUR"}}]}"#,
        )
        .unwrap();
        assert!(quality::rechnung_netto_matches_positions(&netto).is_err());
    }

    #[test]
    fn independent_defects_are_all_reported() {
        let found = failures::<Rechnung>(
            r#"{"istStorno":true,"gesamtnetto":{"wert":"1"},"gesamtsteuer":{"wert":"1"},
                "gesamtbrutto":{"wert":"5"},"steuerbetraege":[{"steuerwert":"9"}]}"#,
        );
        assert_eq!(found.len(), 3, "{found:?}");
    }

    #[test]
    fn currencies_must_agree_only_within_a_sum() {
        contradicts::<Rechnung>(
            r#"{"gesamtsteuer":{"wert":"19","waehrung":"EUR"},
                "steuerbetraege":[{"steuerwert":"19","waehrungscode":"USD"}]}"#,
            "currency mismatch",
        );
        conforms::<Rechnung>(
            r#"{"gesamtnetto":{"wert":"1","waehrung":"EUR"},"gesamtsteuer":{"wert":"0","waehrung":"EUR"},
                "gesamtbrutto":{"wert":"1","waehrung":"EUR"},"zuZahlen":{"wert":"1","waehrung":"CHF"}}"#,
        );
    }

    #[test]
    fn cost_sums() {
        let block = |sum: &str| {
            format!(
                r#"{{"summeKostenblock":{{"wert":"{sum}"}},"kostenpositionen":[
                    {{"betragKostenposition":{{"wert":"1.50"}}}},{{"betragKostenposition":{{"wert":"2.50"}}}}]}}"#
            )
        };
        conforms::<Kostenblock>(&block("4"));
        contradicts::<Kostenblock>(&block("5"), "summeKostenblock");
        conforms::<Fremdkostenblock>(&block("4.00"));
        contradicts::<Fremdkostenblock>(&block("5"), "summeKostenblock");

        let costs = |sum: &str| {
            format!(
                r#"{{"summeKosten":{{"wert":"{sum}"}},"kostenbloecke":[{}]}}"#,
                block("4")
            )
        };
        conforms::<Fremdkosten>(&costs("4"));
        contradicts::<Fremdkosten>(&costs("3"), "summeKosten");
        // A part without an amount makes the list incomplete, not wrong.
        conforms::<Kostenblock>(
            r#"{"summeKostenblock":{"wert":"9"},"kostenpositionen":[{"betragKostenposition":{"wert":"1"}},{}]}"#,
        );
    }

    #[test]
    fn an_offer_variant_is_the_sum_of_its_parts() {
        let json = |kosten: &str, menge: &str, einheit: &str| {
            format!(
                r#"{{"gesamtkosten":{{"wert":"{kosten}"}},"gesamtmenge":{{"wert":"{menge}","einheit":"{einheit}"}},
                    "teile":[
                      {{"gesamtkostenangebotsteil":{{"wert":"100.10"}},"gesamtmengeangebotsteil":{{"wert":"1500","einheit":"KWH"}}}},
                      {{"gesamtkostenangebotsteil":{{"wert":"50"}},"gesamtmengeangebotsteil":{{"wert":"1","einheit":"MWH"}}}}]}}"#
            )
        };
        conforms::<Angebotsvariante>(&json("150.10", "2500", "KWH"));
        conforms::<Angebotsvariante>(&json("150.1", "2.5", "MWH"));
        contradicts::<Angebotsvariante>(&json("150", "2500", "KWH"), "gesamtkosten");
        contradicts::<Angebotsvariante>(&json("150.10", "1501", "KWH"), "gesamtmenge");
        // Units that do not convert leave the sum open.
        conforms::<Angebotsvariante>(&json("150.10", "1", "KUBIKMETER"));
    }

    #[test]
    fn inclusive_bounds_are_not_above_exclusive_ones() {
        let contract = |min: &str, max: &str| {
            format!(
                r#"{{"minimaleAbnahmemenge":{{"wert":"{min}","einheit":"MWH"}},
                    "maximaleAbnahmemenge":{{"wert":"{max}","einheit":"KWH"}}}}"#
            )
        };
        conforms::<Vertragsteil>(&contract("1", "1001"));
        contradicts::<Vertragsteil>(&contract("1", "999"), "minimaleAbnahmemenge");

        conforms::<Preisstaffel>(r#"{"staffelgrenzeVon":"0","staffelgrenzeBis":"100"}"#);
        conforms::<Preisstaffel>(r#"{"staffelgrenzeVon":"100"}"#);
        contradicts::<Preisstaffel>(
            r#"{"staffelgrenzeVon":"100","staffelgrenzeBis":"99.9"}"#,
            "staffelgrenzeVon",
        );
    }

    #[test]
    fn a_relative_price_refers_to_another_position() {
        conforms::<RelativePreisposition>(r#"{"_id":"a","idReferenz":"b"}"#);
        conforms::<RelativePreisposition>(r#"{"idReferenz":"a"}"#);
        contradicts::<RelativePreisposition>(r#"{"_id":"a","idReferenz":"a"}"#, "idReferenz");
    }

    #[test]
    fn a_cancellation_names_the_invoice_it_cancels() {
        contradicts::<Rechnung>(r#"{"istStorno":true}"#, "originalRechnungsnummer");
        contradicts::<Rechnung>(
            r#"{"istStorno":true,"originalRechnungsnummer":" "}"#,
            "originalRechnungsnummer",
        );
        conforms::<Rechnung>(r#"{"istStorno":true,"originalRechnungsnummer":"R-1"}"#);
        conforms::<Rechnung>(r#"{"istStorno":false}"#);
    }

    #[test]
    fn inclusive_starts_are_not_after_exclusive_ends() {
        fn check<T: DeserializeOwned + Validate<Context = ()>>(start: &str, end: &str) {
            let json = |a: &str, b: &str| {
                format!(r#"{{"{start}":"{a}T00:00:00Z","{end}":"{b}T00:00:00Z"}}"#)
            };
            conforms::<T>(&json("2026-01-01", "2026-02-01"));
            // Cancelled before it began: empty, but not contradictory.
            conforms::<T>(&json("2026-01-01", "2026-01-01"));
            contradicts::<T>(&json("2026-02-01", "2026-01-01"), start);
        }
        check::<Vertrag>("vertragsbeginn", "vertragsende");
        check::<Buendelvertrag>("vertragsbeginn", "vertragsende");
        check::<Vertragsteil>("vertragsteilbeginn", "vertragsteilende");
        check::<Kostenposition>("von", "bis");
        check::<Fremdkostenposition>("von", "bis");
    }

    #[test]
    fn a_zeitraum_of_two_instants_is_ordered_by_instant() {
        // Fifteen minutes, though the end is on the earlier calendar date.
        conforms::<Zeitraum>(
            r#"{"startdatum":"2026-01-01","startuhrzeit":"00:30:00+01:00",
                "enddatum":"2025-12-31","enduhrzeit":"23:45:00Z"}"#,
        );
        contradicts::<Zeitraum>(
            r#"{"startdatum":"2026-01-01","startuhrzeit":"10:00:00Z",
                "enddatum":"2026-01-01","enduhrzeit":"09:00:00Z"}"#,
            "start",
        );
    }

    #[test]
    fn price_position_ids_are_unique_within_a_time_slice() {
        let json = |b: &str| {
            format!(
                r#"{{"einheitsPreispositionen":[{{"_id":"a"}}],"relativePreispositionen":[{{"_id":"{b}"}}]}}"#
            )
        };
        conforms::<Tarifpreiszeitscheibe>(&json("b"));
        contradicts::<Tarifpreiszeitscheibe>(&json("a"), "_id");
    }

    #[test]
    fn quality_rules_are_not_conformance_rules() {
        let reversed = r#"{"bilanzierungsbeginn":"2026-02-01T00:00:00Z","bilanzierungsende":"2026-01-01T00:00:00Z"}"#;
        conforms::<Bilanzierung>(reversed);
        assert!(
            quality::bilanzierung_dates_are_ordered(&serde_json::from_str(reversed).unwrap())
                .is_err()
        );

        let invoice = r#"{"gesamtnetto":{"wert":"5"},"gesamtsteuer":{"wert":"2"},"rechnungspositionen":[
            {"gesamtpreis":{"wert":"4"},"steuerbetrag":{"steuerwert":"1"}}]}"#;
        conforms::<Rechnung>(invoice);
        let invoice: Rechnung = serde_json::from_str(invoice).unwrap();
        assert!(quality::rechnung_netto_matches_positions(&invoice).is_err());
        assert!(quality::rechnung_steuer_matches_positions(&invoice).is_err());

        // An empty list and a discount of nothing explain no difference.
        let invoice = Rechnung {
            teilrechnungen: Some(Vec::new()),
            rabatt_netto: serde_json::from_str(r#"{"wert":"0.00"}"#).unwrap(),
            ..invoice
        };
        assert!(quality::rechnung_netto_matches_positions(&invoice).is_err());
        assert!(quality::rechnung_steuer_matches_positions(&invoice).is_err());
    }
}

/// A rule rests on the sentence it quotes, so the sentence has to be there.
/// Quotes are written `*"…"*`.
#[cfg(feature = "json")]
#[test]
fn every_quoted_sentence_is_in_the_schema() {
    use std::{fs, path::Path};

    fn squash(s: &str) -> String {
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }
    fn descriptions(v: &serde_json::Value, out: &mut String) {
        match v {
            serde_json::Value::Object(m) => {
                if let Some(d) = m.get("description").and_then(|d| d.as_str()) {
                    out.push_str(&squash(d));
                    out.push('\n');
                }
                m.values().for_each(|v| descriptions(v, out));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|v| descriptions(v, out)),
            _ => {}
        }
    }
    fn walk(dir: &Path, out: &mut String) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "json") {
                let text = fs::read_to_string(&path).unwrap();
                descriptions(&serde_json::from_str(&text).unwrap(), out);
            }
        }
    }

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut schema = String::new();
    walk(&root.join("generator/schemas"), &mut schema);

    for file in ["src/validation/mod.rs", "site/content/docs/validation.md"] {
        let text = fs::read_to_string(root.join(file)).unwrap();
        let text: Vec<&str> = text
            .lines()
            .map(|l| l.trim().trim_start_matches("///").trim_start_matches('>'))
            .collect();
        let text = squash(&text.join(" "));
        let quotes: Vec<&str> = text
            .split("*\"")
            .skip(1)
            .filter_map(|rest| rest.split_once("\"*").map(|(q, _)| q))
            .collect();
        assert!(!quotes.is_empty(), "{file} quotes nothing");
        for quote in quotes {
            assert!(
                schema.contains(quote),
                "{file} quotes {quote:?}, which the schema does not say"
            );
        }
    }
}
