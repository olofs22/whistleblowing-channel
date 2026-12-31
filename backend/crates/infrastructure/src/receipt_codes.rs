use application::ports::{PortError, ReceiptCodeHash, ReceiptCodes};
use domain::receipt_code::{LENGTH, ReceiptCode};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::secret_key::SecretKey;

/// Stores codes as HMAC-SHA-256. The codes are random enough that no slow hash is needed (ADR 0005).
#[derive(Clone)]
pub struct HmacReceiptCodes {
    key: SecretKey,
}

impl HmacReceiptCodes {
    pub fn new(key: SecretKey) -> Self {
        Self { key }
    }
}

impl ReceiptCodes for HmacReceiptCodes {
    fn generate(&self) -> Result<ReceiptCode, PortError> {
        let mut random = [0; LENGTH];
        getrandom::fill(&mut random).map_err(PortError::new)?;
        Ok(ReceiptCode::from_random(random))
    }

    fn hash(&self, code: &ReceiptCode) -> ReceiptCodeHash {
        ReceiptCodeHash(hmac_sha256(self.key.as_bytes(), code.as_str().as_bytes()))
    }
}

fn hmac_sha256(key: &[u8; 32], message: &[u8]) -> [u8; 32] {
    // HMAC itself pads a short key with zeros to the block size of 64 bytes.
    let mut block = Zeroizing::new([0; 64]);
    block[..key.len()].copy_from_slice(key);
    let mut mac = Hmac::<Sha256>::new((&*block).into());
    mac.update(message);
    mac.finalize().into_bytes().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(key: &str) -> HmacReceiptCodes {
        HmacReceiptCodes::new(SecretKey::from_hex(&key.repeat(32)).unwrap())
    }

    /// Test case 1 in RFC 4231. Its 20-byte key is padded with zeros, as HMAC prescribes.
    #[test]
    fn matches_the_published_test_vector() {
        let mut key = [0; 32];
        key[..20].fill(0x0b);
        assert_eq!(
            hex::encode(hmac_sha256(&key, b"Hi There")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
    }

    #[test]
    fn codes_are_not_repeated() {
        let codes = codes("01");
        assert!(codes.generate().unwrap() != codes.generate().unwrap());
    }

    #[test]
    fn the_hash_depends_on_the_code_and_the_key() {
        let (a, b) = (
            ReceiptCode::from_random([1; LENGTH]),
            ReceiptCode::from_random([2; LENGTH]),
        );
        assert!(codes("01").hash(&a) == codes("01").hash(&a));
        assert!(codes("01").hash(&a) != codes("01").hash(&b));
        assert!(codes("01").hash(&a) != codes("02").hash(&a));
    }
}
