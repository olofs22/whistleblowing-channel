use thiserror::Error;
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error(
    "a key must be 64 hexadecimal characters and not only zeros, for example from `openssl rand -hex 32`"
)]
pub struct InvalidKey;

/// A 256-bit key. Has no `Debug`, and is erased from memory when dropped.
#[derive(Clone, PartialEq, Eq)]
pub struct SecretKey(Zeroizing<[u8; 32]>);

impl SecretKey {
    pub fn from_hex(text: &str) -> Result<Self, InvalidKey> {
        let mut key = Zeroizing::new([0; 32]);
        hex::decode_to_slice(text.trim(), key.as_mut_slice()).map_err(|_| InvalidKey)?;
        // Most likely a placeholder that was never replaced.
        if key.iter().all(|byte| *byte == 0) {
            return Err(InvalidKey);
        }
        Ok(Self(key))
    }

    pub(crate) fn generate() -> Result<Self, getrandom::Error> {
        let mut key = Zeroizing::new([0; 32]);
        getrandom::fill(key.as_mut_slice())?;
        Ok(Self(key))
    }

    pub(crate) fn from_slice(bytes: &[u8]) -> Result<Self, InvalidKey> {
        let mut key = Zeroizing::new([0; 32]);
        if bytes.len() != key.len() {
            return Err(InvalidKey);
        }
        key.copy_from_slice(bytes);
        Ok(Self(key))
    }

    pub(crate) fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_exactly_64_hexadecimal_characters() {
        assert!(SecretKey::from_hex(&"0f".repeat(32)).is_ok());
        for invalid in [
            "",
            "0f",
            &"0f".repeat(33),
            &"zz".repeat(32),
            &"00".repeat(32),
        ] {
            assert!(SecretKey::from_hex(invalid).is_err());
        }
    }
}
