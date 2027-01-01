//! The text every identifier is made of.

use crate::error::{IdentifierError, LengthExpectation};

/// Up to `N` ASCII characters, stored inline, so an identifier is `Copy` and
/// never allocates.
///
/// Unused bytes stay zero and no identifier contains a NUL, so the derived
/// comparisons agree with those of the text.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Ascii<const N: usize> {
    bytes: [u8; N],
    len: u8,
}

impl<const N: usize> Ascii<N> {
    pub(super) const EMPTY: Self = Self {
        bytes: [0; N],
        len: 0,
    };

    /// Takes `s` if it is exactly `N` characters, all ASCII.
    pub(super) fn exact(s: &str) -> Result<Self, IdentifierError> {
        Self::of_length(s, N)
    }

    /// Takes `s` if it is exactly `N - 1` characters, all ASCII: an identifier
    /// still missing its check character.
    pub(super) fn base(s: &str) -> Result<Self, IdentifierError> {
        Self::of_length(s, N - 1)
    }

    fn of_length(s: &str, len: usize) -> Result<Self, IdentifierError> {
        if s.len() != len {
            return Err(IdentifierError::InvalidLength {
                expected: LengthExpectation::Exact(len),
                actual: s.len(),
            });
        }
        let mut text = Self::EMPTY;
        for (position, character) in s.char_indices() {
            if !character.is_ascii() {
                return Err(IdentifierError::InvalidCharacter {
                    position,
                    character,
                });
            }
            text.push(character as u8);
        }
        Ok(text)
    }

    /// Appends one ASCII character; `false` if the text is full.
    pub(super) fn push(&mut self, b: u8) -> bool {
        match self.bytes.get_mut(usize::from(self.len)) {
            Some(slot) if b.is_ascii() => {
                *slot = b;
                self.len += 1;
                true
            }
            _ => false,
        }
    }

    pub(super) fn as_bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }

    pub(super) fn as_str(&self) -> &str {
        // Only ASCII is ever pushed, so this cannot fail.
        std::str::from_utf8(self.as_bytes()).unwrap_or_default()
    }

    /// Requires every character from `start` on to satisfy `ok`.
    pub(super) fn require(
        &self,
        start: usize,
        ok: impl Fn(u8) -> bool,
    ) -> Result<(), IdentifierError> {
        match self.as_bytes().iter().skip(start).position(|&b| !ok(b)) {
            Some(i) => Err(self.invalid_at(start + i)),
            None => Ok(()),
        }
    }

    /// The error for the character at `position`.
    pub(super) fn invalid_at(&self, position: usize) -> IdentifierError {
        IdentifierError::InvalidCharacter {
            position,
            character: char::from(self.bytes[position]),
        }
    }
}

// `Borrow<str>` requires the hash of the text, not of the array.
impl<const N: usize> std::hash::Hash for Ascii<N> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

impl<const N: usize> std::fmt::Debug for Ascii<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.as_str(), f)
    }
}

impl<const N: usize> std::fmt::Write for Ascii<N> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        if s.bytes().all(|b| self.push(b)) {
            Ok(())
        } else {
            Err(std::fmt::Error)
        }
    }
}
