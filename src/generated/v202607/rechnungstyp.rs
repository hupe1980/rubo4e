// @generated — do not edit by hand

crate::enums::bo4e_enum! {
    /// Abbildung verschiedener Rechnungstypen zur Kennzeichnung von Rechnungen
    ///
    /// # Correction / reversal invoices
    ///
    /// BO4E does not model a Korrektur/Storno value in this enum.  The sanctioned
    /// representation is a process label carried as a `ZusatzAttribut` on the
    /// `Rechnung` (e.g. `rechnungsart = "KORREKTURRECHNUNG"`) rather than a
    /// dedicated `Rechnungstyp` variant.  This is an upstream BO4E modelling gap;
    /// if a future schema introduces a correction value it will surface here.
    pub enum Rechnungstyp: "Abbildung verschiedener Rechnungstypen zur Kennzeichnung von Rechnungen" {
        Endkundenrechnung = "ENDKUNDENRECHNUNG",
        Netznutzungsrechnung = "NETZNUTZUNGSRECHNUNG",
        Mehrmindermengenrechnung = "MEHRMINDERMENGENRECHNUNG",
        Messstellenbetriebsrechnung = "MESSSTELLENBETRIEBSRECHNUNG",
        Beschaffungsrechnung = "BESCHAFFUNGSRECHNUNG",
        Ausgleichsenergierechnung = "AUSGLEICHSENERGIERECHNUNG",
        Abschlussrechnung = "ABSCHLUSSRECHNUNG",
        Abschlagsrechnung = "ABSCHLAGSRECHNUNG",
        Turnusrechnung = "TURNUSRECHNUNG",
        Monatsrechnung = "MONATSRECHNUNG",
        Zwischenrechnung = "ZWISCHENRECHNUNG",
        Integrierte13TeRechnung = "INTEGRIERTE_13TE_RECHNUNG",
        Zusaetzliche13TeRechnung = "ZUSAETZLICHE_13TE_RECHNUNG",
    }
}
