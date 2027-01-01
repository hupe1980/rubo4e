// @generated — do not edit by hand

crate::enums::bo4e_enum! {
    /// Bei diesem Enum handelt es sich um die Abbildung von Zählertypen der Sparten Strom und Gas.
    pub enum Zaehlertyp: "Bei diesem Enum handelt es sich um die Abbildung von Zählertypen der Sparten Strom und Gas." {
        Drehstromzaehler = "DREHSTROMZAEHLER",
        Balgengaszaehler = "BALGENGASZAEHLER",
        Drehkolbenzaehler = "DREHKOLBENZAEHLER",
        Leistungszaehler = "LEISTUNGSZAEHLER",
        Maximumzaehler = "MAXIMUMZAEHLER",
        Turbinenradgaszaehler = "TURBINENRADGASZAEHLER",
        Ultraschallgaszaehler = "ULTRASCHALLGASZAEHLER",
        Wechselstromzaehler = "WECHSELSTROMZAEHLER",
        ModerneMesseinrichtung = "MODERNE_MESSEINRICHTUNG",
        /// **Wire spelling:** `INTELLIGENTES_MESSSYSTEM` (three `s`).  ⚠ BO4E spells the
        /// *same* iMSys concept differently across BOs: `Geraetetyp::IntelligentesMessystem`
        /// uses `INTELLIGENTES_MESSYSTEM` (two `s`).  This divergence is upstream, not a
        /// `rubo4e` transcription error; each BO keeps its own canonical spelling.
        IntelligentesMesssystem = "INTELLIGENTES_MESSSYSTEM",
        ElektronischerZaehler = "ELEKTRONISCHER_ZAEHLER",
        Wirbelgaszaehler = "WIRBELGASZAEHLER",
        Wasserzaehler = "WASSERZAEHLER",
    }
}
