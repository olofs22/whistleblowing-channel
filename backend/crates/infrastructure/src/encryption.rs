//! Envelope encryption with one key per case (ADR 0004).

use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};
use thiserror::Error;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::secret_key::SecretKey;

const NONCE_LENGTH: usize = 24;

/// Deliberately says nothing about the data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EncryptionError {
    #[error("no random numbers are available")]
    Random,
    #[error("the data could not be encrypted")]
    Encrypt,
    #[error("the data could not be decrypted: wrong key, or it has been changed or moved")]
    Decrypt,
}

/// What a ciphertext belongs to. Bound to it, so that it cannot be moved to another case or field.
/// The names are part of the stored data and must never change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    CaseKey,
    WhatHappened,
    WhereAndWhen,
    ReporterIdentity,
}

impl Field {
    const fn name(self) -> &'static str {
        match self {
            Self::CaseKey => "case_key",
            Self::WhatHappened => "what_happened",
            Self::WhereAndWhen => "where_and_when",
            Self::ReporterIdentity => "reporter_identity",
        }
    }
}

pub struct MasterKey(SecretKey);

impl MasterKey {
    pub fn new(key: SecretKey) -> Self {
        Self(key)
    }

    /// Creates the key for a new case, together with its encrypted form for storage.
    pub fn create_case_key(&self, case_id: Uuid) -> Result<(CaseKey, Vec<u8>), EncryptionError> {
        let key = SecretKey::generate().map_err(|_| EncryptionError::Random)?;
        let encrypted = encrypt(&self.0, case_id, Field::CaseKey, key.as_bytes())?;
        Ok((CaseKey { case_id, key }, encrypted))
    }

    pub fn open_case_key(
        &self,
        case_id: Uuid,
        encrypted: &[u8],
    ) -> Result<CaseKey, EncryptionError> {
        let bytes = decrypt(&self.0, case_id, Field::CaseKey, encrypted)?;
        let key = SecretKey::from_slice(&bytes).map_err(|_| EncryptionError::Decrypt)?;
        Ok(CaseKey { case_id, key })
    }
}

pub struct CaseKey {
    case_id: Uuid,
    key: SecretKey,
}

impl CaseKey {
    pub fn encrypt(&self, field: Field, text: &str) -> Result<Vec<u8>, EncryptionError> {
        encrypt(&self.key, self.case_id, field, text.as_bytes())
    }

    pub fn decrypt(
        &self,
        field: Field,
        encrypted: &[u8],
    ) -> Result<Zeroizing<String>, EncryptionError> {
        let bytes = decrypt(&self.key, self.case_id, field, encrypted)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| EncryptionError::Decrypt)?;
        Ok(Zeroizing::new(text.to_owned()))
    }
}

/// The case ID has a fixed length, so the two parts cannot be confused.
fn associated_data(case_id: Uuid, field: Field) -> Vec<u8> {
    [case_id.as_bytes().as_slice(), field.name().as_bytes()].concat()
}

fn encrypt(
    key: &SecretKey,
    case_id: Uuid,
    field: Field,
    data: &[u8],
) -> Result<Vec<u8>, EncryptionError> {
    // 192 bits are enough for random nonces never to collide.
    let mut nonce = [0; NONCE_LENGTH];
    getrandom::fill(&mut nonce).map_err(|_| EncryptionError::Random)?;
    let ciphertext = XChaCha20Poly1305::new(key.as_bytes().into())
        .encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: data,
                aad: &associated_data(case_id, field),
            },
        )
        .map_err(|_| EncryptionError::Encrypt)?;
    Ok([nonce.as_slice(), &ciphertext].concat())
}

fn decrypt(
    key: &SecretKey,
    case_id: Uuid,
    field: Field,
    encrypted: &[u8],
) -> Result<Zeroizing<Vec<u8>>, EncryptionError> {
    let (nonce, ciphertext) = encrypted
        .split_first_chunk::<NONCE_LENGTH>()
        .ok_or(EncryptionError::Decrypt)?;
    XChaCha20Poly1305::new(key.as_bytes().into())
        .decrypt(
            &XNonce::from(*nonce),
            Payload {
                msg: ciphertext,
                aad: &associated_data(case_id, field),
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| EncryptionError::Decrypt)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn master(byte: &str) -> MasterKey {
        MasterKey::new(SecretKey::from_hex(&byte.repeat(32)).unwrap())
    }

    #[test]
    fn decrypts_with_the_stored_case_key() {
        let id = Uuid::new_v4();
        let (key, stored) = master("01").create_case_key(id).unwrap();
        let encrypted = key.encrypt(Field::WhatHappened, "Något hände").unwrap();

        let opened = master("01").open_case_key(id, &stored).unwrap();
        let text = opened.decrypt(Field::WhatHappened, &encrypted).unwrap();
        assert_eq!(text.as_str(), "Något hände");
    }

    #[test]
    fn the_same_text_is_never_encrypted_the_same_way() {
        let (key, _) = master("01").create_case_key(Uuid::new_v4()).unwrap();
        assert_ne!(
            key.encrypt(Field::WhatHappened, "x"),
            key.encrypt(Field::WhatHappened, "x")
        );
    }

    #[test]
    fn a_case_key_needs_the_right_master_key_and_case() {
        let id = Uuid::new_v4();
        let (_, stored) = master("01").create_case_key(id).unwrap();
        assert!(master("02").open_case_key(id, &stored).is_err());
        assert!(master("01").open_case_key(Uuid::new_v4(), &stored).is_err());
    }

    #[test]
    fn a_text_cannot_be_moved_to_another_field() {
        let (key, _) = master("01").create_case_key(Uuid::new_v4()).unwrap();
        let encrypted = key.encrypt(Field::ReporterIdentity, "Kim").unwrap();
        assert!(key.decrypt(Field::WhatHappened, &encrypted).is_err());
    }

    #[test]
    fn changed_or_short_data_is_rejected() {
        let (key, _) = master("01").create_case_key(Uuid::new_v4()).unwrap();
        let encrypted = key.encrypt(Field::WhatHappened, "text").unwrap();
        for index in [0, NONCE_LENGTH, encrypted.len() - 1] {
            let mut changed = encrypted.clone();
            changed[index] ^= 1;
            assert!(key.decrypt(Field::WhatHappened, &changed).is_err());
        }
        assert!(key.decrypt(Field::WhatHappened, &encrypted[..10]).is_err());
    }
}
