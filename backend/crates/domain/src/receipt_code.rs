//! The code that lets a reporter return to a case without an account (ADR 0005).

use std::fmt;

/// Crockford Base32: no I, L, O or U, which are easy to misread.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// 20 characters of 5 bits each give 100 bits.
pub const LENGTH: usize = 20;

#[derive(Clone, PartialEq, Eq)]
pub struct ReceiptCode(String);

impl ReceiptCode {
    /// `random` must come from a cryptographic random generator.
    pub fn from_random(random: [u8; LENGTH]) -> Self {
        // 256 is a multiple of 32, so every character is equally likely.
        let characters = random.map(|byte| char::from(ALPHABET[usize::from(byte % 32)]));
        Self(characters.iter().collect())
    }

    /// Reads a code that a person typed. Ignores case, spaces and hyphens, and accepts the letters that Crockford
    /// Base32 leaves out because they are mistaken for digits.
    pub fn parse(text: &str) -> Option<Self> {
        let code = text
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .map(|c| match c.to_ascii_uppercase() {
                'O' => Some('0'),
                'I' | 'L' => Some('1'),
                c if c.is_ascii() && ALPHABET.contains(&(c as u8)) => Some(c),
                _ => None,
            })
            .take(LENGTH + 1)
            .collect::<Option<String>>()?;
        (code.len() == LENGTH).then_some(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Never prints the code.
impl fmt::Debug for ReceiptCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReceiptCode(..)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_twenty_characters_from_the_alphabet() {
        let mut random = [0; LENGTH];
        for (byte, value) in random.iter_mut().zip(12..) {
            *byte = value;
        }
        let code = ReceiptCode::from_random(random);
        assert_eq!(code.as_str(), "CDEFGHJKMNPQRSTVWXYZ");
    }

    #[test]
    fn bytes_outside_the_alphabet_wrap_around() {
        let code = ReceiptCode::from_random([255; LENGTH]);
        assert_eq!(code.as_str(), "Z".repeat(LENGTH));
    }

    #[test]
    fn reads_a_code_the_way_people_write_it() {
        let code = ReceiptCode::parse("CDEFGHJKMNPQRSTVWX01").unwrap();
        for typed in [
            "CDEF-GHJK-MNPQ-RSTV-WX01",
            " cdef ghjk mnpq rstv wx01 ",
            "CDEFGHJKMNPQRSTVWXOI",
            "cdefghjkmnpqrstvwxol",
        ] {
            assert_eq!(ReceiptCode::parse(typed), Some(code.clone()));
        }
    }

    #[test]
    fn rejects_texts_that_cannot_be_codes() {
        let too_long = "0".repeat(LENGTH + 1);
        for text in [
            "",
            "CDEF",
            too_long.as_str(),
            "UDEFGHJKMNPQRSTVWX01",
            "åDEFGHJKMNPQRSTVWX01",
        ] {
            assert_eq!(ReceiptCode::parse(text), None);
        }
    }

    #[test]
    fn debug_output_hides_the_code() {
        let code = ReceiptCode::from_random([0; LENGTH]);
        assert!(!format!("{code:?}").contains('0'));
    }
}
