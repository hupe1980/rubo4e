// @generated — do not edit by hand

crate::enums::bo4e_enum! {
    /// Unterscheidung für hoch- und niedrig-kalorisches Gas.
    ///
    /// # Forward compatibility (H2 blends)
    ///
    /// As of the current schema this enum models only `H_GAS` / `L_GAS`.  Hydrogen
    /// blend qualities expected from the 2026–2028 DVGW G 260 / BNetzA wave are not
    /// yet standardized in BO4E; until they are, such wire values decode to
    /// [`Gasqualitaet::Unknown`].  Do **not** hard-code a speculative wire string —
    /// when BO4E adds the variant it will appear here (and in the CHANGELOG) with
    /// its canonical spelling, and lenient decoding will start resolving it.
    pub enum Gasqualitaet: "Unterscheidung für hoch- und niedrig-kalorisches Gas." {
        HGas = "H_GAS",
        LGas = "L_GAS",
    }
}
