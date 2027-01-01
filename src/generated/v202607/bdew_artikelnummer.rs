// @generated — do not edit by hand

crate::enums::bo4e_enum! {
    /// BDEW Artikelnummern
    ///
    /// # Provenance
    ///
    /// The variants are transcribed 1:1 from the `BdewArtikelnummer` enum of the
    /// pinned BO4E schema release (see the module's schema-version tag, e.g.
    /// `v202607.0.0`).  BO4E does not annotate this enum with the corresponding
    /// *BDEW Codeliste der Artikelnummern und Artikel-IDs* release, so treat the
    /// BO4E schema tag — not a BDEW Codeliste version — as the authoritative
    /// coverage signal.  New codes arrive only via a schema bump; the per-release
    /// CHANGELOG records enum additions.  Values absent from this version decode
    /// to [`BdewArtikelnummer::Unknown`]; use `from_wire` to reject them strictly.
    pub enum BdewArtikelnummer: "BDEW Artikelnummern" {
        Leistung = "LEISTUNG",
        LeistungPauschal = "LEISTUNG_PAUSCHAL",
        Grundpreis = "GRUNDPREIS",
        RegelenergieArbeit = "REGELENERGIE_ARBEIT",
        RegelenergieLeistung = "REGELENERGIE_LEISTUNG",
        NotstromlieferungArbeit = "NOTSTROMLIEFERUNG_ARBEIT",
        NotstromlieferungLeistung = "NOTSTROMLIEFERUNG_LEISTUNG",
        Reservenetzkapazitaet = "RESERVENETZKAPAZITAET",
        Reserveleistung = "RESERVELEISTUNG",
        ZusaetzlicheAblesung = "ZUSAETZLICHE_ABLESUNG",
        PruefgebuehrenAusserplanmaessig = "PRUEFGEBUEHREN_AUSSERPLANMAESSIG",
        Wirkarbeit = "WIRKARBEIT",
        SingulaerGenutzteBetriebsmittel = "SINGULAER_GENUTZTE_BETRIEBSMITTEL",
        AbgabeKwkg = "ABGABE_KWKG",
        Abschlag = "ABSCHLAG",
        Konzessionsabgabe = "KONZESSIONSABGABE",
        EntgeltFernauslesung = "ENTGELT_FERNAUSLESUNG",
        Untermessung = "UNTERMESSUNG",
        Blindmehrarbeit = "BLINDMEHRARBEIT",
        EntgeltAbrechnung = "ENTGELT_ABRECHNUNG",
        Sperrkosten = "SPERRKOSTEN",
        Entsperrkosten = "ENTSPERRKOSTEN",
        Mahnkosten = "MAHNKOSTEN",
        MehrMindermengen = "MEHR_MINDERMENGEN",
        Inkassokosten = "INKASSOKOSTEN",
        Blindmehrleistung = "BLINDMEHRLEISTUNG",
        EntgeltMessungAblesung = "ENTGELT_MESSUNG_ABLESUNG",
        EntgeltEinbauBetriebWartungMesstechnik = "ENTGELT_EINBAU_BETRIEB_WARTUNG_MESSTECHNIK",
        Ausgleichsenergie = "AUSGLEICHSENERGIE",
        Zaehleinrichtung = "ZAEHLEINRICHTUNG",
        WandlerMengenumwerter = "WANDLER_MENGENUMWERTER",
        Kommunikationseinrichtung = "KOMMUNIKATIONSEINRICHTUNG",
        TechnischeSteuereinrichtung = "TECHNISCHE_STEUEREINRICHTUNG",
        Paragraf19StromNevUmlage = "PARAGRAF_19_STROM_NEV_UMLAGE",
        Befestigungseinrichtung = "BEFESTIGUNGSEINRICHTUNG",
        OffshoreHaftungsumlage = "OFFSHORE_HAFTUNGSUMLAGE",
        FixeArbeitsentgeltkomponente = "FIXE_ARBEITSENTGELTKOMPONENTE",
        FixeLeistungsentgeltkomponente = "FIXE_LEISTUNGSENTGELTKOMPONENTE",
        UmlageAbschaltbareLasten = "UMLAGE_ABSCHALTBARE_LASTEN",
        Mehrmenge = "MEHRMENGE",
        Mindermenge = "MINDERMENGE",
        Energiesteuer = "ENERGIESTEUER",
        SmartmeterGateway = "SMARTMETER_GATEWAY",
        Steuerbox = "STEUERBOX",
        MsbInklMessung = "MSB_INKL_MESSUNG",
        AusgleichsenergieUnterdeckung = "AUSGLEICHSENERGIE_UNTERDECKUNG",
    }
}
