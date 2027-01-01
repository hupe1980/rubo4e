// @generated — do not edit by hand

crate::enums::bo4e_enum! {
    /// Klassifiziert einen Tagtyp, an dem ein wiederkehrendes Schaltschema (z.B. die Umschaltzeiten einer
    /// `Zaehlzeitdefinition`) gilt. Die Werte teilen sich in drei Gruppen auf:
    ///
    /// * `TAEGLICH` – gilt an jedem Tag des Jahres.
    /// * Gruppenbezeichnungen (`WERKTAGS`, `WOCHENENDE`, `FEIERTAGS`) – fassen mehrere Wochentage zusammen.
    ///   Was als Feiertag zählt, wird durch den Feiertagskalender der `Zaehlzeitdefinition` bestimmt.
    /// * Einzelne Wochentage (`MONTAGS` … `SONNTAGS`).
    pub enum Wiederholungstyp: "Klassifiziert einen Tagtyp, an dem ein wiederkehrendes Schaltschema (z.B. die Umschaltzeiten einer `Zaehlzeitdefinition`) gilt. Die Werte teilen sich in drei Gruppen auf:  * `TAEGLICH` – gilt an jedem Tag des Jahres. * Gruppenbezeichnungen (`WERKTAGS`, `WOCHENENDE`, `FEIERTAGS`) – fassen mehrere Wochentage zusammen.   Was als Feiertag zählt, wird durch den Feiertagskalender der `Zaehlzeitdefinition` bestimmt. * Einzelne Wochentage (`MONTAGS` … `SONNTAGS`)." {
        Taeglich = "TAEGLICH",
        Werktags = "WERKTAGS",
        Wochenende = "WOCHENENDE",
        Feiertags = "FEIERTAGS",
        Montags = "MONTAGS",
        Dienstags = "DIENSTAGS",
        Mittwochs = "MITTWOCHS",
        Donnerstags = "DONNERSTAGS",
        Freitags = "FREITAGS",
        Samstags = "SAMSTAGS",
        Sonntags = "SONNTAGS",
    }
}
