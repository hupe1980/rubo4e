//! BDEW check-digit procedures shared by the German energy-market identifiers.
//!
//! Source: BDEW Anwendungshilfe **"Identifikatoren in der Marktkommunikation"**,
//! version 1.2 (7 February 2025), chapter 8.
//!
//! The document defines two procedures — and they are the *same* arithmetic:
//!
//! | § | Name | Applies to |
//! |---|------|------------|
//! | 8.1 | Lok- und Waggon-Kennzeichnungsverfahren | BDEW-Codenummer, DVGW-Codenummer, MaLo-ID |
//! | 8.2 | ASCII-Verfahren | Ressourcen-ID (TR/SR/SG/CR), NeLo-ID, NeBe-ID, Paket-ID |
//!
//! Both compute:
//!
//! 1. Map every character of the base to a numeric value.
//!    §8.1 bases are purely numeric, so a digit maps to its own value.
//!    §8.2 bases may contain uppercase letters, which map to their ASCII code
//!    (`A` = 65 … `Z` = 90).
//! 2. Sum the values at **odd** positions (1-indexed 1, 3, 5, … → 0-indexed 0, 2, 4, …).
//! 3. Sum the values at **even** positions and multiply that sum by 2.
//! 4. The check digit is the difference from the sum of (2) and (3) to the next
//!    multiple of 10 — i.e. `(10 - (total % 10)) % 10`, so a total that is already
//!    a multiple of 10 yields check digit `0`.
//!
//! Because a decimal digit maps to itself under both mappings, §8.1 is exactly
//! §8.2 restricted to numeric bases. This module therefore implements the
//! arithmetic **once**, in [`bdew_check_digit`], and exposes two validators that
//! differ only in the character set they accept.
//!
//! ## Reference vectors (from the BDEW document)
//!
//! - §8.1, MaLo-ID base `4137355924` → check digit `1` (full ID `41373559241`)
//! - §8.2, base `A113735592` → check digit `5` (full ID `A1137355925`)

use super::ascii::Ascii;
use crate::error::IdentifierError;

// ─── Core algorithm ──────────────────────────────────────────────────────────

/// Maps a base character to its numeric value for the BDEW check-digit procedures.
///
/// - Decimal digits (`0`–`9`) → their numeric value `0`–`9`.
/// - Uppercase letters (`A`–`Z`) → their ASCII code value (`A` = 65 … `Z` = 90).
///
/// Any other byte maps to its raw ASCII value; callers validate the character set
/// before calling, so such bytes never reach here in practice.
#[inline]
fn char_value(b: u8) -> u32 {
    if b.is_ascii_digit() {
        u32::from(b - b'0')
    } else {
        u32::from(b)
    }
}

/// Computes the BDEW check digit for `base` (chapter 8 — both §8.1 and §8.2).
///
/// Sums the mapped values at odd 1-indexed positions, adds twice the sum at even
/// 1-indexed positions, and returns the difference to the next multiple of 10.
///
/// # Examples (BDEW reference vectors)
///
/// This function is crate-private, so the vectors below are pinned by
/// `tests::bdew_reference_vector_lok_waggon` and
/// `tests::bdew_reference_vector_ascii` rather than by a doctest:
///
/// ```text
/// bdew_check_digit(b"4137355924") == 1   // §8.1 MaLo-ID
/// bdew_check_digit(b"A113735592") == 5   // §8.2 ASCII-Verfahren
/// ```
pub(super) fn bdew_check_digit(base: &[u8]) -> u8 {
    let odd: u32 = base.iter().step_by(2).map(|&b| char_value(b)).sum();
    let even: u32 = base.iter().skip(1).step_by(2).map(|&b| char_value(b)).sum();
    ((10 - ((odd + even * 2) % 10)) % 10) as u8
}

// ─── §8.1: numeric identifiers ───────────────────────────────────────────────

/// Reads a numeric identifier whose last digit is the §8.1 check digit.
pub(super) fn numeric_id<const N: usize>(s: &str) -> Result<Ascii<N>, IdentifierError> {
    let id = Ascii::exact(s)?;
    id.require(0, |b| b.is_ascii_digit())?;
    verify(id)
}

/// Appends the §8.1 check digit to a numeric base.
pub(super) fn numeric_from_base<const N: usize>(base: &str) -> Result<Ascii<N>, IdentifierError> {
    let id = Ascii::base(base)?;
    id.require(0, |b| b.is_ascii_digit())?;
    Ok(complete(id))
}

// ─── §8.2: alphanumeric identifiers ──────────────────────────────────────────

/// Reads an 11-character §8.2 identifier: the Codetyp `prefix`, `[A-Z0-9]` up to
/// position 10, and the check digit.
pub(super) fn ascii_id(s: &str, prefix: &str) -> Result<Ascii<11>, IdentifierError> {
    let id = Ascii::exact(s)?;
    check_body(&id, prefix)?;
    id.require(10, |b| b.is_ascii_digit())?;
    verify(id)
}

/// Appends the §8.2 check digit to a 10-character base.
pub(super) fn ascii_from_base(base: &str, prefix: &str) -> Result<Ascii<11>, IdentifierError> {
    let id = Ascii::base(base)?;
    check_body(&id, prefix)?;
    Ok(complete(id))
}

fn check_body(id: &Ascii<11>, prefix: &str) -> Result<(), IdentifierError> {
    if !id.as_str().starts_with(prefix) {
        return Err(IdentifierError::InvalidFormat {
            description: format!(
                "must start with Codetyp \"{prefix}\", got \"{}\"",
                &id.as_str()[..prefix.len()],
            )
            .into(),
        });
    }
    id.require(0, |b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

fn verify<const N: usize>(id: Ascii<N>) -> Result<Ascii<N>, IdentifierError> {
    let (base, check) = id.as_bytes().split_at(N - 1);
    if check != [b'0' + bdew_check_digit(base)] {
        return Err(IdentifierError::InvalidChecksum);
    }
    Ok(id)
}

fn complete<const N: usize>(mut base: Ascii<N>) -> Ascii<N> {
    base.push(b'0' + bdew_check_digit(base.as_bytes()));
    base
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// BDEW "Identifikatoren in der Marktkommunikation" v1.2, §8.1 worked example.
    #[test]
    fn bdew_reference_vector_lok_waggon() {
        // a) 4 + 3 + 3 + 5 + 2 = 17
        // b) (1 + 7 + 5 + 9 + 4) * 2 = 52
        // c) 17 + 52 = 69
        // d) 70 - 69 = 1
        assert_eq!(bdew_check_digit(b"4137355924"), 1);
    }

    /// BDEW "Identifikatoren in der Marktkommunikation" v1.2, §8.2 worked example.
    #[test]
    fn bdew_reference_vector_ascii() {
        // a) A = 65
        // b) 65 + 1 + 7 + 5 + 9 = 87
        // c) (1 + 3 + 3 + 5 + 2) * 2 = 28
        // d) 87 + 28 = 115
        // e) 120 - 115 = 5
        assert_eq!(bdew_check_digit(b"A113735592"), 5);
    }

    /// A total that is already a multiple of 10 must yield check digit 0, not 10.
    #[test]
    fn multiple_of_ten_yields_zero() {
        assert_eq!(bdew_check_digit(b"0000000000"), 0);
    }
}
