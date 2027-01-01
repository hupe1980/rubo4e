// @generated — do not edit by hand

crate::enums::bo4e_enum! {
    /// Abbildung verschiedener Zustände, die im Rahmen der Rechnungsbearbeitung durchlaufen werden.
    pub enum Rechnungsstatus: "Abbildung verschiedener Zustände, die im Rahmen der Rechnungsbearbeitung durchlaufen werden." {
        Ungeprueft = "UNGEPRUEFT",
        GeprueftOk = "GEPRUEFT_OK",
        GeprueftFehlerhaft = "GEPRUEFT_FEHLERHAFT",
        Gebucht = "GEBUCHT",
        Bezahlt = "BEZAHLT",
    }
}
