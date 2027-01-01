use super::ascii::Ascii;
use crate::error::IdentifierError;

// ─── Grammar ──────────────────────────────────────────────────────────────────
//
// OBIS ID (IEC 62056-61 / BDEW):
//   [A-B:]C.D[.E][*F]
//   [A:]C.D[.E][*F]   (A-only prefix: A present, B absent)
//
// Components:
//   A  – value group A (energy type), optional (default 1)
//   B  – value group B (channel), optional (default 0)
//   C  – value group C (physical quantity), mandatory; C=0 = general metering group
//   D  – value group D (measurement type), mandatory
//   E  – value group E (tariff), optional
//   F  – value group F (billing period), optional; '*' = automatic reset, '&' = reset by hand
//
// Every value group is a single octet (0–255) per IEC 62056-61 §4; a group that
// does not fit in a byte is not an OBIS value group. Leading zeros are accepted
// on input and canonicalised away.
//
// Prefix forms:
//   A-B:   both A and B are present (e.g. "1-0:1.8.0")
//   A:     A is present, B is absent — `ObisComponents::b` will be `None`
//          (e.g. "1:1.8")
//   <none> both A and B absent (e.g. "1.8.1")
// ─────────────────────────────────────────────────────────────────────────────

/// Parsed representation of an OBIS identifier.
///
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct ObisComponents {
    /// Value group A (energy type). `None` means the full `A-B:` prefix was omitted.
    ///
    /// Common values: `1` electricity, `6` heat, `7` gas, `8` water.
    pub a: Option<u8>,
    /// Value group B (channel).
    /// - `Some(b)` when both A and B appear in the `A-B:` prefix.
    /// - `None` when only the `A:` prefix was given (A present, B absent).
    /// - `None` when the entire `A-B:` / `A:` prefix was omitted.
    pub b: Option<u8>,
    /// Value group C (physical quantity) – mandatory.
    ///
    /// `C = 0` identifies the general metering data group per IEC 62056-21 §5.4
    /// and IEC 62056-61 §4.2 (status, date/time, administrative objects).
    pub c: u8,
    /// Value group D (measurement type) – mandatory.
    pub d: u8,
    /// Value group E (tariff) – optional.
    pub e: Option<u8>,
    /// Value group F (billing period) – optional.
    ///
    /// `255` conventionally marks "not used".
    pub f: Option<u8>,
    /// `true` if F is written with `&` instead of `*`: the register was reset by
    /// hand, not automatically.
    pub manual_reset: bool,
}

// ─── Parser helpers ───────────────────────────────────────────────────────────

/// Parses one OBIS value group from the beginning of `s`, returning `(value, rest)`.
///
/// Returns `None` if `s` does not start with a digit, or if the digits do not
/// denote a single octet — value groups are one byte wide (IEC 62056-61 §4), so
/// `256` and up are not OBIS values regardless of how many digits are written.
/// Leading zeros are accepted: `007` and `7` are the same value group.
fn parse_group(s: &str) -> Option<(u8, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    if end == 0 {
        return None;
    }
    let n = s[..end].parse::<u8>().ok()?;
    Some((n, &s[end..]))
}

/// Parses a complete value group, i.e. `parse_group` that must consume all of `s`.
fn parse_whole_group(s: &str) -> Option<u8> {
    match parse_group(s) {
        Some((n, "")) => Some(n),
        _ => None,
    }
}

fn validate_and_parse(s: &str) -> Result<ObisComponents, IdentifierError> {
    if s.is_empty() {
        return Err(IdentifierError::InvalidFormat {
            description: "OBIS code must not be empty".into(),
        });
    }

    /// Every value group failure reads the same way, so build the message once.
    fn bad_group(group: char) -> IdentifierError {
        IdentifierError::InvalidFormat {
            description: format!(
                "{group} component must be a single octet (0-255) per IEC 62056-61"
            )
            .into(),
        }
    }

    // ── Split off optional F component (*F or &F) ────────────────────────────
    let (s, f, manual_reset) = if let Some(idx) = s.rfind(['*', '&']) {
        let f_val = parse_whole_group(&s[idx + 1..]).ok_or_else(|| bad_group('F'))?;
        (&s[..idx], Some(f_val), s[idx..].starts_with('&'))
    } else {
        (s, None, false)
    };

    // ── Split off optional A-B: prefix ───────────────────────────────────────
    let (s, a, b) = if let Some(colon_pos) = s.find(':') {
        let prefix = &s[..colon_pos];
        let rest = &s[colon_pos + 1..];
        // Prefix is either "A" or "A-B"
        if let Some(dash_pos) = prefix.find('-') {
            let a = parse_whole_group(&prefix[..dash_pos]).ok_or_else(|| bad_group('A'))?;
            let b = parse_whole_group(&prefix[dash_pos + 1..]).ok_or_else(|| bad_group('B'))?;
            (rest, Some(a), Some(b))
        } else {
            let a = parse_whole_group(prefix).ok_or_else(|| bad_group('A'))?;
            (rest, Some(a), None)
        }
    } else {
        (s, None, None)
    };

    // ── Parse mandatory C.D[.E] ──────────────────────────────────────────────
    let (c, rest) = parse_group(s).ok_or_else(|| bad_group('C'))?;

    if !rest.starts_with('.') {
        return Err(IdentifierError::InvalidFormat {
            description: "expected '.' separator between C and D".into(),
        });
    }
    let rest = &rest[1..];

    let (d, rest) = parse_group(rest).ok_or_else(|| bad_group('D'))?;

    let (e, rest_after_e) = if let Some(after_dot) = rest.strip_prefix('.') {
        let (e_val, remainder) = parse_group(after_dot).ok_or_else(|| bad_group('E'))?;
        (Some(e_val), remainder)
    } else {
        (None, rest)
    };

    if !rest_after_e.is_empty() {
        return Err(IdentifierError::InvalidFormat {
            description: "unexpected trailing characters after OBIS code".into(),
        });
    }

    Ok(ObisComponents {
        a,
        b,
        c,
        d,
        e,
        f,
        manual_reset,
    })
}

/// Writes the components in the form `[A-B:]C.D[.E][*F]`.
impl std::fmt::Display for ObisComponents {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.a, self.b) {
            (Some(a), Some(b)) => write!(f, "{a}-{b}:")?,
            (Some(a), None) => write!(f, "{a}:")?,
            (None, _) => {}
        }
        write!(f, "{}.{}", self.c, self.d)?;
        if let Some(e) = self.e {
            write!(f, ".{e}")?;
        }
        if let Some(group_f) = self.f {
            let separator = if self.manual_reset { '&' } else { '*' };
            write!(f, "{separator}{group_f}")?;
        }
        Ok(())
    }
}

#[cfg(any(feature = "schemars", feature = "utoipa"))]
macro_rules! octet {
    () => {
        "0*(?:25[0-5]|2[0-4][0-9]|1?[0-9]?[0-9])"
    };
}

#[cfg(any(feature = "schemars", feature = "utoipa"))]
macro_rules! obis_pattern {
    () => {
        concat!(
            "^(?:",
            octet!(),
            "(?:-",
            octet!(),
            ")?:)?",
            octet!(),
            "[.]",
            octet!(),
            "(?:[.]",
            octet!(),
            ")?(?:[*&]",
            octet!(),
            ")?$"
        )
    };
}

// ─── Type ────────────────────────────────────────────────────────────────────

identifier! {
    /// An OBIS code (IEC 62056-61): which quantity a meter reading measures.
    ///
    /// Grammar: `[A-B:]C.D[.E][*F]`. Every value group is a number from 0 to 255;
    /// C and D are mandatory.
    ///
    /// Leading zeros are dropped, so `01.08` and `1.8` are the same code. The
    /// separator before F is kept, because `&` and `*` mean different things: a
    /// register reset by hand, and one reset automatically.
    ///
    /// The order of codes is that of their text, not of their numbers.
    ///
    /// ```
    /// use rubo4e::identifiers::ObisCode;
    ///
    /// let code = ObisCode::new("1-0:1.8.0*255").unwrap();
    /// assert_eq!(code.components().d, 8);
    /// assert_eq!(code.to_pia_string(), "1-0:1.8.0");
    ///
    /// assert_eq!(ObisCode::new("01-00:01.08.00").unwrap(), "1-0:1.8.0");
    /// assert!(ObisCode::new("1.8.0&255").unwrap().components().manual_reset);
    /// assert!(ObisCode::new("1.300").is_err());
    /// ```
    ObisCode(23),
    schema = OBIS_CODE,
    expecting = "an OBIS code (e.g. \"1-0:1.8.0*255\")",
}

impl ObisCode {
    /// Reads an OBIS code.
    ///
    /// # Errors
    /// [`IdentifierError::InvalidFormat`], naming the value group at fault.
    pub fn new(s: &str) -> Result<Self, IdentifierError> {
        Ok(Self::from_components(validate_and_parse(s)?))
    }

    fn from_components(components: ObisComponents) -> Self {
        use std::fmt::Write as _;

        let mut text = Ascii::EMPTY;
        // 23 characters hold the longest code, `255-255:255.255.255*255`.
        write!(text, "{components}").expect("an OBIS code is at most 23 characters");
        Self(text)
    }

    /// The value groups of this code.
    #[must_use]
    pub fn components(&self) -> ObisComponents {
        validate_and_parse(self).expect("checked on construction")
    }

    /// The code without value group F, as an EDIFACT PIA segment carries it.
    ///
    /// A missing `A-B:` prefix stays missing: the code does not say which medium
    /// it is about, and this does not guess.
    #[must_use]
    pub fn to_pia_string(&self) -> String {
        self.split(['*', '&']).next().unwrap_or_default().to_owned()
    }
}

/// The OBIS grammar as a regular expression. Leading zeros are allowed, because
/// reading accepts them.
#[cfg(any(feature = "schemars", feature = "utoipa"))]
pub(crate) const OBIS_PATTERN: &str = obis_pattern!();

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── Valid inputs ──────────────────────────────────────────────────────────

    #[test]
    fn c_dot_d_only() {
        let c = ObisCode::new("1.8").unwrap();
        let p = c.components();
        assert_eq!(
            (p.a, p.b, p.c, p.d, p.e, p.f),
            (None, None, 1, 8, None, None)
        );
    }

    #[test]
    fn c_dot_d_dot_e() {
        let c = ObisCode::new("1.8.1").unwrap();
        let p = c.components();
        assert_eq!(
            (p.a, p.b, p.c, p.d, p.e, p.f),
            (None, None, 1, 8, Some(1), None)
        );
    }

    #[test]
    fn a_b_colon_c_dot_d_dot_e() {
        let c = ObisCode::new("1-0:1.8.1").unwrap();
        let p = c.components();
        assert_eq!(
            (p.a, p.b, p.c, p.d, p.e, p.f),
            (Some(1), Some(0), 1, 8, Some(1), None)
        );
    }

    #[test]
    fn with_f_component_star() {
        let c = ObisCode::new("1-0:1.8.0*255").unwrap();
        let p = c.components();
        assert_eq!(
            (p.a, p.b, p.c, p.d, p.e, p.f),
            (Some(1), Some(0), 1, 8, Some(0), Some(255))
        );
    }

    #[test]
    fn with_f_component_ampersand() {
        let c = ObisCode::new("1-0:1.8.0&255").unwrap();
        let p = c.components();
        assert_eq!(p.f, Some(255));
        // `&` marks a reset by hand; it is not another spelling of `*`.
        assert!(p.manual_reset);
        assert_eq!(c, "1-0:1.8.0&255");
        assert_ne!(c, ObisCode::new("1-0:1.8.0*255").unwrap());
    }

    #[test]
    fn a_colon_without_b() {
        // Some implementations omit B: "1:1.8.1"
        let c = ObisCode::new("1:1.8.1").unwrap();
        let p = c.components();
        assert_eq!((p.a, p.b, p.c, p.d, p.e), (Some(1), None, 1, 8, Some(1)));
    }

    #[test]
    fn c_zero_is_valid() {
        // C=0 identifies the general metering data group per IEC 62056-21 §5.4 /
        // IEC 62056-61 §4.2 (status, date/time, administrative objects).
        let c = ObisCode::new("0-0:0.0.0*0").unwrap();
        let p = c.components();
        assert_eq!(
            (p.a, p.b, p.c, p.d, p.e, p.f),
            (Some(0), Some(0), 0, 0, Some(0), Some(0))
        );
        // A=0, B=0 with C=1 are also valid.
        let c2 = ObisCode::new("0-0:1.0.0*0").unwrap();
        let p2 = c2.components();
        assert_eq!(
            (p2.a, p2.b, p2.c, p2.d, p2.f),
            (Some(0), Some(0), 1, 0, Some(0))
        );
    }

    #[test]
    fn display_preserves_input() {
        let input = "1-0:1.8.1";
        assert_eq!(ObisCode::new(input).unwrap().to_string(), input);
    }

    // ── Rendering ─────────────────────────────────────────────────────────────

    #[test]
    fn to_pia_drops_f() {
        let c = ObisCode::new("1-0:1.8.0*255").unwrap();
        assert_eq!(c.to_pia_string(), "1-0:1.8.0");
    }

    #[test]
    fn canonical_form_preserves_f() {
        let c = ObisCode::new("1-0:1.8.0*255").unwrap();
        assert_eq!(c.as_str(), "1-0:1.8.0*255");
    }

    #[test]
    fn pia_and_canonical_agree_when_there_is_no_f() {
        let s = "1-0:1.8.1";
        let c = ObisCode::new(s).unwrap();
        assert_eq!(c.to_pia_string(), s);
        assert_eq!(c.as_str(), s);
    }

    /// `as_str`, `as_ref`, `Display`, and `Deref` must all agree — they are the
    /// same canonical string, not independently rendered views.
    #[test]
    fn every_string_view_agrees() {
        let c = ObisCode::new("01-00:01.08.00&255").unwrap();
        assert_eq!(c.as_str(), "1-0:1.8.0&255");
        assert_eq!(c.as_ref(), c.as_str());
        assert_eq!(c.to_string(), c.as_str());
        assert_eq!(&*c, c.as_str());
    }

    #[test]
    fn round_trip() {
        let s = "1-0:1.8.0*255";
        let c = s.parse::<ObisCode>().unwrap();
        assert_eq!(c.to_string(), s);
    }

    // ── Canonicalisation ─────────────────────────────────────────────────────

    /// Codes that denote the same value must be equal and hash alike, whatever
    /// spelling they arrived in.
    #[test]
    fn equal_values_are_equal_regardless_of_spelling() {
        use std::collections::HashSet;

        for (a, b) in [
            ("01-00:01.08.00", "1-0:1.8.0"),     // leading zeros
            ("0001.0008", "1.8"),                // leading zeros, no prefix
            ("01:01.08.01*0255", "1:1.8.1*255"), // both, A-only prefix
        ] {
            let (x, y) = (ObisCode::new(a).unwrap(), ObisCode::new(b).unwrap());
            assert_eq!(x, y, "{a} vs {b}");
            assert_eq!(x.as_str(), y.as_str(), "{a} vs {b}");
            let set: HashSet<_> = [x, y].into_iter().collect();
            assert_eq!(set.len(), 1, "{a} and {b} must hash alike");
        }
    }

    /// Canonicalisation must be idempotent: re-parsing a canonical string is a
    /// no-op, so serialize → deserialize can never drift.
    #[test]
    fn canonicalisation_is_idempotent() {
        for input in [
            "1-0:1.8.0*255",
            "01-00:01.08.00&0255",
            "1:1.8",
            "0.0",
            "1.8.1",
        ] {
            let once = ObisCode::new(input).unwrap();
            let twice = ObisCode::new(once.as_str()).unwrap();
            assert_eq!(once, twice, "{input}");
            assert_eq!(once.as_str(), twice.as_str(), "{input}");
        }
    }

    /// `components()` must describe exactly the canonical string, so the two can
    /// never disagree about what the value is.
    #[test]
    fn components_and_canonical_string_agree() {
        for input in ["1-0:1.8.0*255", "01:01.08", "0000.0000", "1.8.1"] {
            let code = ObisCode::new(input).unwrap();
            let reparsed = ObisCode::new(code.as_str()).unwrap();
            assert_eq!(code.components(), reparsed.components(), "{input}");
        }
    }

    /// The accessor is a copy of stored data — repeated calls are stable and
    /// cannot panic on any constructable value.
    #[test]
    fn components_is_a_stable_accessor() {
        let c = ObisCode::new("1-0:1.8.0*255").unwrap();
        assert_eq!(c.components(), c.components());
    }

    // ── Invalid inputs ────────────────────────────────────────────────────────

    #[test]
    fn empty_string_fails() {
        assert!(matches!(
            ObisCode::new("").unwrap_err(),
            IdentifierError::InvalidFormat { .. }
        ));
    }

    #[test]
    fn missing_d_component_fails() {
        assert!(matches!(
            ObisCode::new("1.").unwrap_err(),
            IdentifierError::InvalidFormat { .. }
        ));
    }

    #[test]
    fn missing_c_component_fails() {
        assert!(matches!(
            ObisCode::new(".8").unwrap_err(),
            IdentifierError::InvalidFormat { .. }
        ));
    }

    #[test]
    fn trailing_garbage_fails() {
        assert!(matches!(
            ObisCode::new("1.8.1.2").unwrap_err(),
            IdentifierError::InvalidFormat { .. }
        ));
    }

    #[test]
    fn non_numeric_c_fails() {
        assert!(matches!(
            ObisCode::new("A.8").unwrap_err(),
            IdentifierError::InvalidFormat { .. }
        ));
    }

    #[test]
    fn non_numeric_f_fails() {
        assert!(matches!(
            ObisCode::new("1.8*abc").unwrap_err(),
            IdentifierError::InvalidFormat { .. }
        ));
    }

    // ── Octet range (IEC 62056-61 §4) ────────────────────────────────────────

    /// Every value group is one byte, so 255 is the largest legal value and 256
    /// is not an OBIS value group at all.
    #[test]
    fn value_groups_are_octets() {
        // 255 is the documented maximum and must be accepted in every position.
        let max = ObisCode::new("255-255:255.255.255*255").unwrap();
        let p = max.components();
        assert_eq!(
            (p.a, p.b, p.c, p.d, p.e, p.f),
            (Some(255), Some(255), 255, 255, Some(255), Some(255))
        );

        // 256 overflows the octet in each position.
        for over in [
            "256-0:1.8.0",
            "1-256:1.8.0",
            "1-0:256.8.0",
            "1-0:1.256.0",
            "1-0:1.8.256",
            "1-0:1.8.0*256",
        ] {
            assert!(
                matches!(
                    ObisCode::new(over),
                    Err(IdentifierError::InvalidFormat { .. })
                ),
                "{over} must be rejected: OBIS value groups are single octets"
            );
        }
    }

    /// The out-of-range message must name the offending group, not just say
    /// "invalid" — otherwise a bad F reads the same as a bad A.
    #[test]
    fn octet_overflow_names_the_group() {
        for (input, group) in [
            ("256-0:1.8", 'A'),
            ("1-256:1.8", 'B'),
            ("300.8", 'C'),
            ("1.300", 'D'),
            ("1.8.300", 'E'),
            ("1.8*300", 'F'),
        ] {
            let msg = ObisCode::new(input).unwrap_err().to_string();
            assert!(
                msg.contains(group),
                "error for {input:?} should name group {group}: {msg}"
            );
        }
    }

    // ── Trait contracts ──────────────────────────────────────────────────────

    /// `Borrow<str>` promises that a borrowed key hashes and compares exactly as
    /// the owned one does — otherwise a `HashMap` lookup by `&str` misses keys
    /// that are present, with no error to show for it.
    #[test]
    fn borrowing_as_str_finds_the_same_entry() {
        use std::collections::HashMap;

        let mut by_code: HashMap<ObisCode, u32> = HashMap::new();
        by_code.insert(ObisCode::new("1-0:1.8.0").unwrap(), 7);

        assert_eq!(by_code.get("1-0:1.8.0"), Some(&7));
        // …and the canonical spelling is the one to look up with.
        assert_eq!(by_code.get("01-00:01.08.00"), None);
    }

    /// Every other identifier is `Ord`, and the module docs promise it for all of
    /// them; a `BTreeMap` keyed by OBIS code must compile and order stably.
    #[test]
    fn codes_order_totally_by_canonical_string() {
        use std::collections::BTreeMap;

        let mut m: BTreeMap<ObisCode, u32> = BTreeMap::new();
        for s in ["1-0:2.8.0", "1-0:1.8.0", "1-0:1.8.1"] {
            m.insert(ObisCode::new(s).unwrap(), 0);
        }
        assert_eq!(
            m.keys().map(ObisCode::as_str).collect::<Vec<_>>(),
            ["1-0:1.8.0", "1-0:1.8.1", "1-0:2.8.0"]
        );
    }

    /// Leading zeros are an accepted spelling of an in-range group, not an
    /// overflow — `0255` is 255, and `00001` is 1.
    #[test]
    fn leading_zeros_do_not_overflow_the_octet() {
        assert_eq!(
            ObisCode::new("0001-0000:0001.0008.0000*0255")
                .unwrap()
                .as_str(),
            "1-0:1.8.0*255"
        );
    }
}
