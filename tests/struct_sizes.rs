//! Identifiers are `Copy` and stay small: their text, plus one byte of length.

#![cfg(feature = "identifiers")]

use rubo4e::identifiers::*;
use std::mem::size_of;

fn assert_copy<T: Copy + Send + Sync>() {}

macro_rules! sizes {
    ($($ty:ident = $len:literal),+ $(,)?) => {$(
        assert_copy::<$ty>();
        assert_eq!(size_of::<$ty>(), $len + 1, stringify!($ty));
    )+};
}

#[test]
fn identifiers_are_copy_and_as_large_as_their_text() {
    sizes!(
        MaloId = 11,
        NeloId = 11,
        NebeId = 11,
        CrId = 11,
        SgId = 11,
        SrId = 11,
        TrId = 11,
        PaketId = 11,
        MarktpartnerId = 13,
        Lokationsbuendelcode = 13,
        LokationsbuendelObjektcode = 13,
        EicCode = 16,
        BilanzkreisId = 16,
        BilanzierungsgebietId = 16,
        ObisCode = 23,
        MeloId = 33,
        Zaehlpunktbezeichnung = 33,
        Iban = 34,
        Bic = 11,
    );
}
