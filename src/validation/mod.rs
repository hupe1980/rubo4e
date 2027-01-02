//! Cross-field business-rule validators for BO4E types, plus the
//! [`Validated`] wrapper.
//!
//! ## Validation is recursive
//!
//! `.validate()` on a BO checks its own cross-field rules **and descends into
//! every nested BO and COM**, reporting each failure at its path —
//! `rechnungsperiode`, `kostenbloecke[0].kostenpositionen[0]`.
//!
//! BO4E declares almost every field optional, so the rules are the invariants it
//! states in prose, and they fire on values that are there. The one that asks for
//! a field is the Stornorechnung, which must name the invoice it cancels.
//!
//! ## Cross-field validators
//!
//! Each has the signature [`garde`] expects, and is wired onto the generated
//! struct with `#[garde(custom(...))]`:
//!
//! ```text
//! fn validate_xxx(value: &T, context: &()) -> Result<(), garde::Error>
//! ```
//!
//! They exist only with both `validate` and `versioned`.

/// A zero-cost wrapper around a value that has been checked against all garde validation
/// rules.
///
/// `Validated<T>` is the only way to get a value that is guaranteed to satisfy
/// every business-rule invariant declared on `T` — and, because validation
/// descends into nested BOs and COMs, on everything `T` contains.
///
/// It is a proof about the *rules*, not about completeness: BO4E declares almost
/// every field optional, so a `Validated<Rechnung>` may still be missing fields
/// your AHB requires. Enforce those at your ingest boundary.
///
/// # Construction
///
/// Use [`Validated::new`] to validate and wrap a value.  Unwrap with [`Validated::into_inner`]
/// or by dereferencing (`&*validated`).
///
/// # Examples
///
/// ```
/// # #[cfg(feature = "versioned")] {
/// use rubo4e::validation::Validated;
/// use rubo4e::current::{Adresse, Geokoordinaten, Marktlokation};
///
/// // Two Ortsangaben — they would disagree about where the location is.
/// let conflicting = Marktlokation {
///     lokationsadresse: Some(Adresse::default()),
///     geoadresse: Some(Geokoordinaten::default()),
///     ..Default::default()
/// };
/// match Validated::new(conflicting) {
///     Ok(v)  => panic!("unexpectedly valid: {:?}", v.marktlokations_id),
///     Err(r) => assert!(r.iter().count() > 0),
/// }
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Validated<T>(T);

impl<T> Validated<T>
where
    T: garde::Validate,
    T::Context: Default,
{
    /// Validates `value` using its [`garde::Validate`] impl.
    ///
    /// Returns `Ok(Validated(value))` if all rules pass, or a [`garde::Report`]
    /// describing every failure.
    pub fn new(value: T) -> Result<Self, garde::Report> {
        value.validate()?;
        Ok(Self(value))
    }

    /// Consumes the wrapper and returns the inner (validated) value.
    #[inline]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> std::ops::Deref for Validated<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> AsRef<T> for Validated<T> {
    #[inline]
    fn as_ref(&self) -> &T {
        &self.0
    }
}

#[cfg(feature = "serde")]
impl<T: serde::Serialize> serde::Serialize for Validated<T> {
    /// Serializes the inner (validated) value transparently.
    ///
    /// Consumers who receive a `Validated<T>` can serialize it without
    /// unwrapping, while retaining the type-level proof of validity.
    #[inline]
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}

#[cfg(feature = "serde")]
impl<'de, T> serde::Deserialize<'de> for Validated<T>
where
    T: serde::Deserialize<'de> + garde::Validate,
    T::Context: Default,
{
    /// Deserializes `T`, then runs its rules — the same recursive check
    /// [`Validated::new`] runs. This is what makes the wrapper usable as a
    /// request body:
    ///
    /// ```
    /// # #[cfg(all(feature = "versioned", feature = "json"))] {
    /// use rubo4e::current::Marktlokation;
    /// use rubo4e::validation::Validated;
    ///
    /// // A Marktlokation may carry at most one of the three Ortsangaben.
    /// let ok = r#"{"marktlokationsId":"51238696781","lokationsadresse":{"ort":"Bremen"}}"#;
    /// let malo: Validated<Marktlokation> = serde_json::from_str(ok).unwrap();
    /// assert_eq!(malo.lokationsadresse.as_ref().unwrap().ort.as_deref(), Some("Bremen"));
    ///
    /// // …and one that carries two does not decode at all.
    /// let bad = r#"{"lokationsadresse":{"ort":"Bremen"},"geoadresse":{"breitengrad":"53.1"}}"#;
    /// let err = serde_json::from_str::<Validated<Marktlokation>>(bad).unwrap_err();
    /// assert!(err.to_string().contains("Ortsangabe"), "{err}");
    /// # }
    /// ```
    ///
    /// The failure arrives as the deserializer's error type, which renders the
    /// whole `garde::Report` into its message. Decode a plain `T` and call
    /// [`Validated::new`] where you need the structured report back.
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = T::deserialize(d)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "versioned")]
mod rules;

/// Stamps out a validation sub-module for a given schema version (e.g. `v202607`).
///
/// The functions only name fields; the arithmetic is in `rules`. Each series
/// gets its own module, so a renamed field or a new rule can diverge. Which
/// struct runs which rule is in the generator (`cross_field_validators`).
#[cfg(feature = "versioned")]
macro_rules! impl_validators {
    ($ver:ident) => {
        pub mod $ver {
            //! The cross-field rules of one schema series. `.validate()` runs them.
            use crate::generated::$ver::*;
            #[cfg(any(feature = "time", feature = "decimal"))]
            use crate::validation::rules::check_order;
            #[cfg(feature = "decimal")]
            use crate::validation::rules::{
                check_product, check_sum, check_total, Amount, Product,
            };

            type Outcome = Result<(), garde::Error>;

            fn at_most_one_ortsangabe(present: [(&'static str, bool); 3]) -> Outcome {
                let set = || present.iter().filter(|(_, is_set)| *is_set);
                if set().count() <= 1 {
                    return Ok(());
                }
                let names: Vec<&str> = set().map(|(name, _)| *name).collect();
                Err(garde::Error::new(format!(
                    "at most one Ortsangabe may be set, but {} are",
                    names.join(", ")
                )))
            }

            /// **At most one** of `lokationsadresse`, `geoadresse` and
            /// `katasterinformation`.
            ///
            /// The schema calls them alternatives: *"Alternativ zu einer
            /// postalischen Adresse kann hier ein Ort mittels Geokoordinaten
            /// angegeben werden"*. None at all conforms: a location referenced
            /// from another document often carries little more than its ID.
            pub fn validate_marktlokation(v: &Marktlokation, _: &()) -> Outcome {
                at_most_one_ortsangabe([
                    ("lokationsadresse", v.lokationsadresse.is_some()),
                    ("geoadresse", v.geoadresse.is_some()),
                    ("katasterinformation", v.katasterinformation.is_some()),
                ])
            }

            /// **At most one** of `messadresse`, `geoadresse` and
            /// `katasterinformation`; see [`validate_marktlokation`].
            pub fn validate_messlokation(v: &Messlokation, _: &()) -> Outcome {
                at_most_one_ortsangabe([
                    ("messadresse", v.messadresse.is_some()),
                    ("geoadresse", v.geoadresse.is_some()),
                    ("katasterinformation", v.katasterinformation.is_some()),
                ])
            }

            /// `vertragsbeginn` *"(inklusiv)"* not after `vertragsende` *"(exklusiv)"*.
            #[cfg(feature = "time")]
            pub fn validate_vertrag_dates(v: &Vertrag, _: &()) -> Outcome {
                check_order(
                    ("vertragsbeginn", v.vertragsbeginn),
                    ("vertragsende", v.vertragsende),
                )
            }

            /// `vertragsbeginn` *"(inklusiv)"* not after `vertragsende` *"(exklusiv)"*.
            #[cfg(feature = "time")]
            pub fn validate_buendelvertrag_dates(v: &Buendelvertrag, _: &()) -> Outcome {
                check_order(
                    ("vertragsbeginn", v.vertragsbeginn),
                    ("vertragsende", v.vertragsende),
                )
            }

            /// `vertragsteilbeginn` *"(inklusiv)"* not after `vertragsteilende`
            /// *"(exklusiv)"*.
            #[cfg(feature = "time")]
            pub fn validate_vertragsteil_dates(v: &Vertragsteil, _: &()) -> Outcome {
                check_order(
                    ("vertragsteilbeginn", v.vertragsteilbeginn),
                    ("vertragsteilende", v.vertragsteilende),
                )
            }

            /// `von`, *"inklusiver von-Zeitpunkt"*, not after `bis`, *"exklusiver
            /// bis-Zeitpunkt"*.
            #[cfg(feature = "time")]
            pub fn validate_kostenposition_dates(v: &Kostenposition, _: &()) -> Outcome {
                check_order(("von", v.von), ("bis", v.bis))
            }

            /// `von`, *"inklusiver von-Zeitpunkt"*, not after `bis`, *"exklusiver
            /// bis-Zeitpunkt"*.
            #[cfg(feature = "time")]
            pub fn validate_fremdkostenposition_dates(v: &Fremdkostenposition, _: &()) -> Outcome {
                check_order(("von", v.von), ("bis", v.bis))
            }

            /// A `Zeitraum` states something, and does not end before it starts.
            ///
            /// With all four date and time fields it is a pair of points in time
            /// and those are compared: two offsets can put the later instant on
            /// the earlier calendar date. Otherwise the dates are, and since
            /// both are *"inklusiv"*, `startdatum == enddatum` is one day.
            ///
            /// An unparsable Uhrzeit is not reported: the schema states no rule
            /// about it. Read it with `startuhrzeit_parsed`.
            pub fn validate_zeitraum(v: &Zeitraum, _: &()) -> Outcome {
                if v.dauer.is_none()
                    && v.startdatum.is_none()
                    && v.enddatum.is_none()
                    && v.startuhrzeit.is_none()
                    && v.enduhrzeit.is_none()
                {
                    return Err(garde::Error::new(
                        "Zeitraum must have at least one of: dauer, startdatum/enddatum, \
                         or startuhrzeit/enduhrzeit",
                    ));
                }
                #[cfg(feature = "time")]
                if let (Some(Ok(start)), Some(Ok(end))) = (v.start_instant(), v.end_instant()) {
                    return check_order(("start", Some(start)), ("end", Some(end)));
                }
                #[cfg(feature = "time")]
                check_order(("startdatum", v.startdatum), ("enddatum", v.enddatum))?;
                Ok(())
            }

            /// A Stornorechnung names the invoice it cancels: *"im Falle "true"
            /// findet sich im Attribut "originalrechnungsnummer" die Nummer der
            /// Originalrechnung"*.
            pub fn validate_rechnung_storno(v: &Rechnung, _: &()) -> Outcome {
                let named = v
                    .original_rechnungsnummer
                    .as_deref()
                    .is_some_and(|n| !n.trim().is_empty());
                if v.ist_storno == Some(true) && !named {
                    return Err(garde::Error::new(
                        "istStorno is true, but originalRechnungsnummer is not stated",
                    ));
                }
                Ok(())
            }

            #[cfg(feature = "decimal")]
            fn amount(b: &Option<Betrag>) -> Amount<'_> {
                b.as_ref().map_or((None, None), |b| {
                    (b.wert, b.waehrung.as_ref().map(Waehrungscode::as_wire))
                })
            }

            #[cfg(feature = "decimal")]
            fn tax(s: &Steuerbetrag) -> Amount<'_> {
                let currency = s.waehrungscode.as_ref().map(Waehrungscode::as_wire);
                (s.steuerwert, currency)
            }

            /// `gesamtbrutto` is *"Die Summe aus Netto- und Steuerbetrag"*.
            ///
            /// `zuZahlen` is not checked: its formula subtracts a
            /// `rabattBrutto` the schema does not have.
            #[cfg(feature = "decimal")]
            pub fn validate_rechnung_brutto(v: &Rechnung, _: &()) -> Outcome {
                check_sum(
                    "gesamtbrutto",
                    amount(&v.gesamtbrutto),
                    "gesamtnetto and gesamtsteuer",
                    [amount(&v.gesamtnetto), amount(&v.gesamtsteuer)],
                )
            }

            /// `steuerbetraege`: *"die Summe dieser Beträge ergibt den Wert für
            /// gesamtsteuer"*.
            #[cfg(feature = "decimal")]
            pub fn validate_rechnung_steuer(v: &Rechnung, _: &()) -> Outcome {
                check_sum(
                    "gesamtsteuer",
                    amount(&v.gesamtsteuer),
                    "steuerbetraege",
                    v.steuerbetraege.iter().flatten().map(tax),
                )
            }

            /// `summeKostenblock` is *"Die Summe aller Kostenpositionen dieses
            /// Blocks"*.
            #[cfg(feature = "decimal")]
            pub fn validate_kostenblock_summe(v: &Kostenblock, _: &()) -> Outcome {
                check_sum(
                    "summeKostenblock",
                    amount(&v.summe_kostenblock),
                    "kostenpositionen",
                    v.kostenpositionen
                        .iter()
                        .flatten()
                        .map(|p| amount(&p.betrag_kostenposition)),
                )
            }

            /// `summeKostenblock` is *"Die Summe aller Kostenpositionen dieses
            /// Blocks"*.
            #[cfg(feature = "decimal")]
            pub fn validate_fremdkostenblock_summe(v: &Fremdkostenblock, _: &()) -> Outcome {
                check_sum(
                    "summeKostenblock",
                    amount(&v.summe_kostenblock),
                    "kostenpositionen",
                    v.kostenpositionen
                        .iter()
                        .flatten()
                        .map(|p| amount(&p.betrag_kostenposition)),
                )
            }

            /// `summeKosten` is *"Die Gesamtsumme über alle Kostenblöcke und
            /// -positionen"*. `Kosten.summeKosten` is a list whose entries the
            /// schema does not explain, so it is not checked.
            #[cfg(feature = "decimal")]
            pub fn validate_fremdkosten_summe(v: &Fremdkosten, _: &()) -> Outcome {
                check_sum(
                    "summeKosten",
                    amount(&v.summe_kosten),
                    "kostenbloecke",
                    v.kostenbloecke
                        .iter()
                        .flatten()
                        .map(|b| amount(&b.summe_kostenblock)),
                )
            }

            /// `gesamtkosten` are *"Aufsummierte Kosten aller Angebotsteile"*.
            #[cfg(feature = "decimal")]
            pub fn validate_angebotsvariante_kosten(v: &Angebotsvariante, _: &()) -> Outcome {
                check_sum(
                    "gesamtkosten",
                    amount(&v.gesamtkosten),
                    "teile",
                    v.teile
                        .iter()
                        .flatten()
                        .map(|t| amount(&t.gesamtkostenangebotsteil)),
                )
            }

            /// `gesamtmenge` is *"Aufsummierte Wirkarbeitsmenge aller
            /// Angebotsteile"*. Skipped when a unit does not convert.
            #[cfg(feature = "decimal")]
            pub fn validate_angebotsvariante_menge(v: &Angebotsvariante, _: &()) -> Outcome {
                let Some((total, unit)) = v
                    .gesamtmenge
                    .as_ref()
                    .and_then(|m| Some((m.wert?, m.einheit.as_ref())))
                else {
                    return Ok(());
                };
                let parts: Option<Vec<_>> = v
                    .teile
                    .iter()
                    .flatten()
                    .map(|t| in_unit(t.gesamtmengeangebotsteil.as_ref()?, unit))
                    .collect();
                match parts {
                    Some(parts) => check_total("gesamtmenge", total, 0, "teile", &parts),
                    None => Ok(()),
                }
            }

            /// The quantity as a number of `unit`.
            #[cfg(feature = "decimal")]
            fn in_unit(
                menge: &Menge,
                unit: Option<&Mengeneinheit>,
            ) -> Option<rust_decimal::Decimal> {
                let wert = menge.wert?;
                match (menge.einheit.as_ref(), unit) {
                    (None, None) => Some(wert),
                    (Some(from), Some(to)) => {
                        let (numerator, denominator) = from.ratio_to(to)?;
                        wert.checked_mul(numerator)?.checked_div(denominator)
                    }
                    _ => None,
                }
            }

            /// `minimaleAbnahmemenge` *"(inklusiv)"* not above
            /// `maximaleAbnahmemenge` *"(exklusiv)"*. Skipped when the units do not
            /// convert.
            #[cfg(feature = "decimal")]
            pub fn validate_vertragsteil_mengen(v: &Vertragsteil, _: &()) -> Outcome {
                let (Some(min), Some(max)) = (&v.minimale_abnahmemenge, &v.maximale_abnahmemenge)
                else {
                    return Ok(());
                };
                let unit = max.einheit.as_ref();
                check_order(
                    ("minimaleAbnahmemenge", in_unit(min, unit)),
                    ("maximaleAbnahmemenge", max.wert),
                )
            }

            /// `staffelgrenzeVon`, *"Inklusiver unterer Wert"*, not above
            /// `staffelgrenzeBis`, *"Exklusiver oberer Wert"*.
            #[cfg(feature = "decimal")]
            pub fn validate_preisstaffel_grenzen(v: &Preisstaffel, _: &()) -> Outcome {
                check_order(
                    ("staffelgrenzeVon", v.staffelgrenze_von),
                    ("staffelgrenzeBis", v.staffelgrenze_bis),
                )
            }

            /// `idReferenz` *"Referenziert auf eine andere Preisposition"*, so not
            /// on its own `_id`.
            pub fn validate_relative_preisposition_referenz(
                v: &RelativePreisposition,
                _: &(),
            ) -> Outcome {
                match (&v.id, &v.id_referenz) {
                    (Some(id), Some(referenz)) if id == referenz => Err(garde::Error::new(
                        format!("idReferenz {referenz:?} names this Preisposition itself"),
                    )),
                    _ => Ok(()),
                }
            }

            /// Price times quantity, in the units the document states.
            ///
            /// Skipped when the units leave the product open: no currency unit
            /// on the price, an amount in another currency, or a reference unit
            /// the quantity does not convert into.
            #[cfg(feature = "decimal")]
            fn price_times_quantity(
                name: &str,
                stated: &Option<Betrag>,
                price: &Option<Preis>,
                quantity: &Option<Menge>,
            ) -> Outcome {
                use rust_decimal::Decimal;

                let (Some(stated), Some(price), Some(quantity)) = (stated, price, quantity) else {
                    return Ok(());
                };
                let (Some(amount), Some(p), Some(q)) = (stated.wert, price.wert, quantity.wert)
                else {
                    return Ok(());
                };
                if !matches!(stated.waehrung, None | Some(Waehrungscode::Eur)) {
                    return Ok(());
                }
                let per_euro = match price.einheit {
                    Some(Waehrungseinheit::Eur) => Decimal::ONE,
                    Some(Waehrungseinheit::Ct) => Decimal::ONE_HUNDRED,
                    _ => return Ok(()),
                };
                let ratio = match (&quantity.einheit, &price.bezugswert) {
                    (None, None) => Some((Decimal::ONE, Decimal::ONE)),
                    (Some(from), Some(to)) => from.ratio_to(to),
                    _ => None,
                };
                let Some((numerator, denominator)) = ratio else {
                    return Ok(());
                };
                let Some(denominator) = denominator.checked_mul(per_euro) else {
                    return Ok(());
                };
                check_product(
                    name,
                    amount,
                    Some("EUR"),
                    &Product {
                        price: p,
                        quantity: q,
                        numerator,
                        denominator,
                    },
                )
            }

            /// `betragKostenposition` is the result of *"<Menge * Einzelpreis>"*.
            ///
            /// The other formula in the schema, for a position with a
            /// `zeitmenge`, needs the day count of the year, which the document
            /// does not carry. Such a position is skipped.
            #[cfg(feature = "decimal")]
            pub fn validate_kostenposition_betrag(v: &Kostenposition, _: &()) -> Outcome {
                if v.zeitmenge.is_some() {
                    return Ok(());
                }
                price_times_quantity(
                    "betragKostenposition",
                    &v.betrag_kostenposition,
                    &v.einzelpreis,
                    &v.menge,
                )
            }

            /// As [`validate_kostenposition_betrag`]; the schema text is the same.
            #[cfg(feature = "decimal")]
            pub fn validate_fremdkostenposition_betrag(v: &Fremdkostenposition, _: &()) -> Outcome {
                if v.zeitmenge.is_some() {
                    return Ok(());
                }
                price_times_quantity(
                    "betragKostenposition",
                    &v.betrag_kostenposition,
                    &v.einzelpreis,
                    &v.menge,
                )
            }

            /// `positionskosten` are *"Kosten (positionspreis * positionsmenge)"*.
            #[cfg(feature = "decimal")]
            pub fn validate_angebotsposition_kosten(v: &Angebotsposition, _: &()) -> Outcome {
                price_times_quantity(
                    "positionskosten",
                    &v.positionskosten,
                    &v.positionspreis,
                    &v.positionsmenge,
                )
            }

            /// `gesamtpreis` is *"einzelpreis * positionsMenge * (Faktor aus
            /// zeitbezogeneMenge)"*. A position with a time part is skipped: the
            /// factor depends on how months and days are counted.
            #[cfg(feature = "decimal")]
            pub fn validate_rechnungsposition_gesamtpreis(
                v: &Rechnungsposition,
                _: &(),
            ) -> Outcome {
                if v.zeitbezogene_menge.is_some() || v.zeiteinheit.is_some() {
                    return Ok(());
                }
                price_times_quantity(
                    "gesamtpreis",
                    &v.gesamtpreis,
                    &v.einzelpreis,
                    &v.positions_menge,
                )
            }

            /// *"Das `_id` Feld der unterschiedlichen Preispositionen muss
            /// innerhalb einer `Tarifpreiszeitscheibe` entsprechend unique
            /// sein."*
            pub fn validate_tarifpreiszeitscheibe_ids(
                v: &Tarifpreiszeitscheibe,
                _: &(),
            ) -> Outcome {
                let mut ids: Vec<&str> = Vec::new();
                ids.extend(
                    v.einheits_preispositionen
                        .iter()
                        .flatten()
                        .filter_map(|p| p.id.as_deref()),
                );
                ids.extend(
                    v.lastvariable_preispositionen
                        .iter()
                        .flatten()
                        .filter_map(|p| p.id.as_deref()),
                );
                ids.extend(
                    v.relative_preispositionen
                        .iter()
                        .flatten()
                        .filter_map(|p| p.id.as_deref()),
                );
                ids.extend(
                    v.zeitvariable_preispositionen
                        .iter()
                        .flatten()
                        .filter_map(|p| p.id.as_deref()),
                );
                ids.sort_unstable();
                match ids.windows(2).find(|w| w[0] == w[1]) {
                    Some(w) => Err(garde::Error::new(format!(
                        "two Preispositionen share the _id {:?}",
                        w[0]
                    ))),
                    None => Ok(()),
                }
            }

            /// Data-quality rules this crate considers sensible, which **BO4E
            /// does not state**.
            ///
            /// Nothing here is wired into `#[derive(garde::Validate)]`, so
            /// `.validate()` and [`Validated<T>`](crate::validation::Validated)
            /// never run it. That keeps `.validate()` answering "does this
            /// conform to BO4E" — a claim you can make about a document a
            /// counterparty sent.
            ///
            /// Call these by name: typically on documents you produce, or as a
            /// warning rather than a rejection on documents you receive.
            ///
            /// ```
            /// # #[cfg(all(feature = "versioned", feature = "decimal"))] {
            /// use rubo4e::current::{Betrag, Rechnung};
            /// use rubo4e::validation::current::quality;
            /// use garde::Validate as _;
            /// use rust_decimal::Decimal;
            ///
            /// let netto = Betrag { wert: Some(Decimal::from(100)), ..Default::default() };
            /// let partial = Rechnung {
            ///     gesamtnetto: Some(netto.clone()),
            ///     gesamtsteuer: Some(netto),
            ///     ..Default::default()   // gesamtbrutto omitted
            /// };
            ///
            /// // Conformance is unaffected — BO4E requires none of the three.
            /// assert!(partial.validate().is_ok());
            /// // The house rule is available separately.
            /// assert!(quality::rechnung_totals_are_complete(&partial).is_err());
            /// # }
            /// ```
            pub mod quality {
                use super::*;

                /// `bilanzierungsbeginn` should not be after `bilanzierungsende`.
                ///
                /// The schema describes neither field, so this is no conformance
                /// rule.
                ///
                /// # Errors
                /// A [`garde::Error`] naming both dates.
                #[cfg(feature = "time")]
                pub fn bilanzierung_dates_are_ordered(v: &Bilanzierung) -> Outcome {
                    check_order(
                        ("bilanzierungsbeginn", v.bilanzierungsbeginn),
                        ("bilanzierungsende", v.bilanzierungsende),
                    )
                }

                #[cfg(feature = "decimal")]
                fn has_teilrechnungen(v: &Rechnung) -> bool {
                    v.teilrechnungen.as_ref().is_some_and(|t| !t.is_empty())
                }

                /// `gesamtnetto` should be the sum of the positions' `gesamtpreis`.
                ///
                /// The schema says *"Die Summe der Nettobeträge der
                /// Rechnungsteile"* but never calls `gesamtpreis` net, so reading
                /// it that way is an inference. Skipped with `teilrechnungen` or a
                /// `rabattNetto`, whose place in the sum the schema leaves open.
                ///
                /// # Errors
                /// A [`garde::Error`] naming the sum and the stated total.
                #[cfg(feature = "decimal")]
                pub fn rechnung_netto_matches_positions(v: &Rechnung) -> Outcome {
                    let discount = v.rabatt_netto.as_ref().and_then(|b| b.wert);
                    if has_teilrechnungen(v) || discount.is_some_and(|d| !d.is_zero()) {
                        return Ok(());
                    }
                    check_sum(
                        "gesamtnetto",
                        amount(&v.gesamtnetto),
                        "rechnungspositionen",
                        v.rechnungspositionen
                            .iter()
                            .flatten()
                            .map(|p| amount(&p.gesamtpreis)),
                    )
                }

                /// `gesamtsteuer` should be the sum of the positions' taxes.
                ///
                /// *"Die Summe der Steuerbeträge der Rechnungsteile"*, but tax is
                /// commonly computed per rate over the whole invoice, which
                /// differs from the per-line sum by rounding.
                ///
                /// # Errors
                /// A [`garde::Error`] naming the sum and the stated total.
                #[cfg(feature = "decimal")]
                pub fn rechnung_steuer_matches_positions(v: &Rechnung) -> Outcome {
                    if has_teilrechnungen(v) {
                        return Ok(());
                    }
                    check_sum(
                        "gesamtsteuer",
                        amount(&v.gesamtsteuer),
                        "rechnungspositionen",
                        v.rechnungspositionen
                            .iter()
                            .flatten()
                            .map(|p| p.steuerbetrag.as_ref().map_or((None, None), tax)),
                    )
                }

                /// All three invoice totals must be present, or none of them.
                ///
                /// `gesamtbrutto = gesamtnetto + gesamtsteuer`, so any two
                /// determine the third, and stating exactly two makes the reader
                /// do arithmetic the sender could have. BO4E marks none of the
                /// three `required`, which is why this is not a conformance rule.
                ///
                /// Fewer than two stated is not reported: an invoice may
                /// legitimately carry only a gross total.
                ///
                /// # Errors
                /// A [`garde::Error`] naming the missing total, so this composes
                /// into a `garde` pipeline of your own.
                // Without `decimal` the amounts are `String` and the body
                // compiles away, so `v` goes unread.
                #[cfg_attr(not(feature = "decimal"), allow(unused_variables))]
                pub fn rechnung_totals_are_complete(v: &Rechnung) -> Result<(), garde::Error> {
                    #[cfg(feature = "decimal")]
                    {
                        let stated = [
                            ("gesamtnetto", v.gesamtnetto.as_ref().and_then(|b| b.wert)),
                            ("gesamtsteuer", v.gesamtsteuer.as_ref().and_then(|b| b.wert)),
                            ("gesamtbrutto", v.gesamtbrutto.as_ref().and_then(|b| b.wert)),
                        ];
                        let missing: Vec<&str> = stated
                            .iter()
                            .filter(|(_, amount)| amount.is_none())
                            .map(|(name, _)| *name)
                            .collect();
                        if missing.len() == 1 {
                            return Err(garde::Error::new(format!(
                                "two of the three invoice totals are stated, so {} is \
                                 derivable and should be stated too",
                                missing[0],
                            )));
                        }
                    }
                    Ok(())
                }
            }
        }
    };
}

#[cfg(feature = "versioned")]
impl_validators!(v202607);

/// The validators for the current stable BO4E schema series — the counterpart
/// of [`rubo4e::current`](crate::current).
///
/// Import from here for the same reason you import types from `crate::current`:
/// so that no downstream file has to name a schema version, and a CI guard that
/// greps for `rubo4e::v202607` stays clean. It resolves to the same functions as
/// [`v202607`], which `tests/validation.rs` pins.
///
/// ```
/// # #[cfg(all(feature = "versioned", feature = "validate"))] {
/// use rubo4e::current::Zeitraum;
/// use rubo4e::validation::current::validate_zeitraum;
///
/// // An empty Zeitraum carries no information, whichever path you call it by.
/// assert!(validate_zeitraum(&Zeitraum::default(), &()).is_err());
/// # }
/// ```
///
/// The [`quality`](current::quality) submodule comes along with it.
#[cfg(feature = "versioned")]
#[cfg_attr(docsrs, doc(cfg(feature = "versioned")))]
pub mod current {
    pub use super::v202607::*;
}

/// A single structured validation failure, extracted from a [`garde::Report`].
///
/// Use [`report_errors`] to convert a `garde::Report` into a list of these.
#[cfg(feature = "validate")]
#[cfg_attr(docsrs, doc(cfg(feature = "validate")))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationFailure {
    /// Dot-separated field path, e.g. `"betrag.wert"` or `"positionen[2].name"`.
    pub path: String,
    /// Human-readable error message for this field.
    pub message: String,
}

/// Flattens a [`garde::Report`] into one [`ValidationFailure`] per field error.
///
/// `garde::Report` only implements `Display` — one string with every failure in
/// it — which is unusable for anything but a log line. The flattened form lets
/// callers:
/// - render structured API error responses
/// - log individual field names with key-value pairs
/// - build test assertions per field
///
/// # Example
/// ```
/// # #[cfg(feature = "versioned")] {
/// use rubo4e::validation::{report_errors, Validated};
/// use rubo4e::current::{Adresse, Geokoordinaten, Marktlokation};
///
/// let conflicting = Marktlokation {
///     lokationsadresse: Some(Adresse::default()),
///     geoadresse: Some(Geokoordinaten::default()),
///     ..Default::default()
/// };
/// let report = Validated::new(conflicting).unwrap_err();
/// let failures = report_errors(&report);
/// assert!(!failures.is_empty());
/// for failure in &failures {
///     eprintln!("  {}: {}", failure.path, failure.message);
/// }
/// # }
/// ```
#[cfg(feature = "validate")]
#[cfg_attr(docsrs, doc(cfg(feature = "validate")))]
pub fn report_errors(report: &garde::Report) -> Vec<ValidationFailure> {
    report
        .iter()
        .map(|(path, error)| ValidationFailure {
            path: path.to_string(),
            message: error.to_string(),
        })
        .collect()
}
