//! Envelope encryption with one key per case (ADR 0004).

use std::borrow::Cow;

use application::ports::ReceiptCodeHash;
use chacha20poly1305::{
    KeyInit, XChaCha20Poly1305, XNonce,
    aead::{Aead, Payload},
};
use chrono::NaiveDate;
use domain::message::{Author, MessageKind};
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
    WhatHappened,
    WhereAndWhen,
    ReporterIdentity,
    /// Everything about the message is included, so that it cannot change place, sender, kind or date.
    Message {
        author: Author,
        kind: MessageKind,
        number: i32,
        sent_on: NaiveDate,
    },
}

impl Field {
    fn name(self) -> Cow<'static, str> {
        match self {
            Self::WhatHappened => "what_happened".into(),
            Self::WhereAndWhen => "where_and_when".into(),
            Self::ReporterIdentity => "reporter_identity".into(),
            Self::Message {
                author,
                kind,
                number,
                sent_on,
            } => {
                let author = match author {
                    Author::Reporter => "reporter",
                    Author::CaseHandler => "case_handler",
                };
                let kind = match kind {
                    // Also the format from before messages had kinds, so that older ones can still be read.
                    MessageKind::Message => "message",
                    MessageKind::Acknowledgement => "acknowledgement",
                    MessageKind::Feedback => "feedback",
                };
                format!("{kind}/{author}/{number}/{sent_on}").into()
            }
        }
    }
}

#[derive(Clone)]
pub struct MasterKey(SecretKey);

impl MasterKey {
    pub fn new(key: SecretKey) -> Self {
        Self(key)
    }

    /// Creates the key for a new case, together with its encrypted form for storage.
    pub fn create_case_key(
        &self,
        case_id: Uuid,
        code: ReceiptCodeHash,
        received_on: NaiveDate,
    ) -> Result<(CaseKey, Vec<u8>), EncryptionError> {
        let key = SecretKey::generate().map_err(|_| EncryptionError::Random)?;
        let encrypted = encrypt(
            &self.0,
            &case_key_data(case_id, code, received_on),
            key.as_bytes(),
        )?;
        Ok((CaseKey { case_id, key }, encrypted))
    }

    pub fn open_case_key(
        &self,
        case_id: Uuid,
        code: ReceiptCodeHash,
        received_on: NaiveDate,
        encrypted: &[u8],
    ) -> Result<CaseKey, EncryptionError> {
        let bytes = decrypt(
            &self.0,
            &case_key_data(case_id, code, received_on),
            encrypted,
        )?;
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
        encrypt(&self.key, &field_data(self.case_id, field), text.as_bytes())
    }

    pub fn decrypt(
        &self,
        field: Field,
        encrypted: &[u8],
    ) -> Result<Zeroizing<String>, EncryptionError> {
        let bytes = decrypt(&self.key, &field_data(self.case_id, field), encrypted)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| EncryptionError::Decrypt)?;
        Ok(Zeroizing::new(text.to_owned()))
    }
}

// Associated data is authenticated but not secret. The case ID and the hash have fixed lengths, so the parts cannot
// be confused.

fn field_data(case_id: Uuid, field: Field) -> Vec<u8> {
    [case_id.as_bytes().as_slice(), field.name().as_bytes()].concat()
}

/// Includes the receipt code, so that a case only opens with the code it was created with, and the date, which decides
/// the deadlines.
fn case_key_data(case_id: Uuid, code: ReceiptCodeHash, received_on: NaiveDate) -> Vec<u8> {
    [
        case_id.as_bytes().as_slice(),
        b"case_key",
        &code.0,
        received_on.to_string().as_bytes(),
    ]
    .concat()
}

fn encrypt(
    key: &SecretKey,
    associated_data: &[u8],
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
                aad: associated_data,
            },
        )
        .map_err(|_| EncryptionError::Encrypt)?;
    Ok([nonce.as_slice(), &ciphertext].concat())
}

fn decrypt(
    key: &SecretKey,
    associated_data: &[u8],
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
                aad: associated_data,
            },
        )
        .map(Zeroizing::new)
        .map_err(|_| EncryptionError::Decrypt)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: ReceiptCodeHash = ReceiptCodeHash([1; 32]);

    fn day(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 1, day).unwrap()
    }

    fn master(byte: &str) -> MasterKey {
        MasterKey::new(SecretKey::from_hex(&byte.repeat(32)).unwrap())
    }

    #[test]
    fn decrypts_with_the_stored_case_key() {
        let id = Uuid::new_v4();
        let (key, stored) = master("01").create_case_key(id, CODE, day(10)).unwrap();
        let encrypted = key.encrypt(Field::WhatHappened, "Något hände").unwrap();

        let opened = master("01")
            .open_case_key(id, CODE, day(10), &stored)
            .unwrap();
        let text = opened.decrypt(Field::WhatHappened, &encrypted).unwrap();
        assert_eq!(text.as_str(), "Något hände");
    }

    #[test]
    fn the_same_text_is_never_encrypted_the_same_way() {
        let (key, _) = master("01")
            .create_case_key(Uuid::new_v4(), CODE, day(10))
            .unwrap();
        assert_ne!(
            key.encrypt(Field::WhatHappened, "x"),
            key.encrypt(Field::WhatHappened, "x")
        );
    }

    #[test]
    fn a_case_key_needs_the_right_master_key_case_receipt_code_and_date() {
        let id = Uuid::new_v4();
        let (_, stored) = master("01").create_case_key(id, CODE, day(10)).unwrap();
        let other_code = ReceiptCodeHash([2; 32]);
        assert!(
            master("01")
                .open_case_key(id, other_code, day(10), &stored)
                .is_err()
        );
        assert!(
            master("01")
                .open_case_key(id, CODE, day(11), &stored)
                .is_err()
        );
        assert!(
            master("02")
                .open_case_key(id, CODE, day(10), &stored)
                .is_err()
        );
        assert!(
            master("01")
                .open_case_key(Uuid::new_v4(), CODE, day(10), &stored)
                .is_err()
        );
    }

    #[test]
    fn a_text_cannot_be_moved_to_another_field() {
        let (key, _) = master("01")
            .create_case_key(Uuid::new_v4(), CODE, day(10))
            .unwrap();
        let encrypted = key.encrypt(Field::ReporterIdentity, "Kim").unwrap();
        assert!(key.decrypt(Field::WhatHappened, &encrypted).is_err());
    }

    #[test]
    fn a_message_cannot_change_position_author_kind_or_date() {
        let (key, _) = master("01")
            .create_case_key(Uuid::new_v4(), CODE, day(10))
            .unwrap();
        let field = |author, kind, number, sent_on| Field::Message {
            author,
            kind,
            number,
            sent_on,
        };
        let (handler, ordinary) = (Author::CaseHandler, MessageKind::Message);
        let original = field(handler, ordinary, 1, day(15));
        // Messages that were stored before kinds existed depend on this exact format.
        assert_eq!(original.name(), "message/case_handler/1/2027-01-15");
        let encrypted = key.encrypt(original, "Hi").unwrap();
        assert!(key.decrypt(original, &encrypted).is_ok());
        for changed in [
            field(handler, ordinary, 2, day(15)),
            field(Author::Reporter, ordinary, 1, day(15)),
            field(handler, MessageKind::Acknowledgement, 1, day(15)),
            field(handler, MessageKind::Feedback, 1, day(15)),
            field(handler, ordinary, 1, day(16)),
        ] {
            assert!(key.decrypt(changed, &encrypted).is_err());
        }
    }

    #[test]
    fn changed_or_short_data_is_rejected() {
        let (key, _) = master("01")
            .create_case_key(Uuid::new_v4(), CODE, day(10))
            .unwrap();
        let encrypted = key.encrypt(Field::WhatHappened, "text").unwrap();
        for index in [0, NONCE_LENGTH, encrypted.len() - 1] {
            let mut changed = encrypted.clone();
            changed[index] ^= 1;
            assert!(key.decrypt(Field::WhatHappened, &changed).is_err());
        }
        assert!(key.decrypt(Field::WhatHappened, &encrypted[..10]).is_err());
    }
}
