// @generated — do not edit by hand

crate::enums::bo4e_enum! {
    /// Auflistung möglicher abzurechnender Gerätetypen.
    pub enum Geraetetyp: "Auflistung möglicher abzurechnender Gerätetypen." {
        Multiplexanlage = "MULTIPLEXANLAGE",
        Pauschalanlage = "PAUSCHALANLAGE",
        Verstaerkeranlage = "VERSTAERKERANLAGE",
        Summationsgeraet = "SUMMATIONSGERAET",
        Impulsgeber = "IMPULSGEBER",
        Mengenumwerter = "MENGENUMWERTER",
        Stromwandler = "STROMWANDLER",
        Spannungswandler = "SPANNUNGSWANDLER",
        Kombimesswandler = "KOMBIMESSWANDLER",
        Blockstromwandler = "BLOCKSTROMWANDLER",
        Datenlogger = "DATENLOGGER",
        Kommunikationsanschluss = "KOMMUNIKATIONSANSCHLUSS",
        Modem = "MODEM",
        Telekommunikationseinrichtung = "TELEKOMMUNIKATIONSEINRICHTUNG",
        ModerneMesseinrichtung = "MODERNE_MESSEINRICHTUNG",
        /// **Wire spelling:** `INTELLIGENTES_MESSYSTEM` (two `s`).  ⚠ BO4E spells the
        /// *same* iMSys concept differently across BOs: `Zaehlertyp::IntelligentesMesssystem`
        /// uses `INTELLIGENTES_MESSSYSTEM` (three `s`).  This divergence is upstream, not a
        /// `rubo4e` transcription error; each BO keeps its own canonical spelling.
        IntelligentesMessystem = "INTELLIGENTES_MESSYSTEM",
        Steuereinrichtung = "STEUEREINRICHTUNG",
        Tarifschaltgeraet = "TARIFSCHALTGERAET",
        Rundsteuerempfaenger = "RUNDSTEUEREMPFAENGER",
        OptionaleZusZaehleinrichtung = "OPTIONALE_ZUS_ZAEHLEINRICHTUNG",
        MesswandlersatzImsMme = "MESSWANDLERSATZ_IMS_MME",
        KombimesswandlerImsMme = "KOMBIMESSWANDLER_IMS_MME",
        TarifschaltgeraetImsMme = "TARIFSCHALTGERAET_IMS_MME",
        RundsteuerempfaengerImsMme = "RUNDSTEUEREMPFAENGER_IMS_MME",
        TemperaturKompensation = "TEMPERATUR_KOMPENSATION",
        HoechstbelastungsAnzeiger = "HOECHSTBELASTUNGS_ANZEIGER",
        SonstigesGeraet = "SONSTIGES_GERAET",
        Edl21 = "EDL_21",
        Edl40Zaehleraufsatz = "EDL_40_ZAEHLERAUFSATZ",
        Edl40 = "EDL_40",
        Telefonanschluss = "TELEFONANSCHLUSS",
        ModemGsm = "MODEM_GSM",
        ModemGprs = "MODEM_GPRS",
        ModemFunk = "MODEM_FUNK",
        ModemGsmOLg = "MODEM_GSM_O_LG",
        ModemGsmMLg = "MODEM_GSM_M_LG",
        ModemFestnetz = "MODEM_FESTNETZ",
        ModemGprsMLg = "MODEM_GPRS_M_LG",
        PlcKom = "PLC_KOM",
        EthernetKom = "ETHERNET_KOM",
        DslKom = "DSL_KOM",
        LteKom = "LTE_KOM",
        KompaktMu = "KOMPAKT_MU",
        SystemMu = "SYSTEM_MU",
        TemperaturMu = "TEMPERATUR_MU",
        ZustandsMu = "ZUSTANDS_MU",
    }
}
