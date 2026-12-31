//! Single-process WebAuthn ceremonies. Only verified credentials and session digests persist.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use application::handler::SessionHash;
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;
use uuid::Uuid;
use webauthn_rs::prelude::*;
use zeroize::Zeroizing;

use crate::database::Database;

pub const SESSION_SECONDS: i32 = 3600;
pub const CHALLENGE_SECONDS: u64 = 300;
const MAX_PENDING: usize = 1024;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("authentication failed")]
    Denied,
    #[error("authentication unavailable")]
    Unavailable,
}

use AuthError::{Denied, Unavailable};

impl From<sqlx::Error> for AuthError {
    fn from(_: sqlx::Error) -> Self {
        Unavailable
    }
}

fn random_token() -> Result<Zeroizing<String>, AuthError> {
    let mut bytes = Zeroizing::new([0u8; 32]);
    getrandom::fill(bytes.as_mut()).map_err(|_| Unavailable)?;
    Ok(Zeroizing::new(hex::encode(bytes.as_slice())))
}

fn digest(token: &str) -> Result<[u8; 32], AuthError> {
    if token.len() != 64 || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Denied);
    }
    Ok(Sha256::digest(token.as_bytes()).into())
}

enum Ceremony {
    Enroll([u8; 32], PasskeyRegistration),
    SignIn(Uuid, Box<Passkey>, PasskeyAuthentication),
}

struct Pending {
    started: Instant,
    account: Uuid,
    ceremony: Ceremony,
}

pub struct Passkeys {
    db: Database,
    origin: String,
    webauthn: Webauthn,
    pending: Mutex<HashMap<[u8; 32], Pending>>,
}

impl Passkeys {
    pub fn new(db: Database, origin: String) -> Result<Self, AuthError> {
        let url = Url::parse(&origin).map_err(|_| Unavailable)?;
        let domain = url.domain().ok_or(Unavailable)?;
        if origin != url.origin().ascii_serialization()
            || !(url.scheme() == "https" || (domain == "localhost" && url.scheme() == "http"))
        {
            return Err(Unavailable);
        }
        let webauthn = WebauthnBuilder::new(domain, &url)
            .map_err(|_| Unavailable)?
            .rp_name("Whistleblowing channel")
            .build()
            .map_err(|_| Unavailable)?;
        Ok(Self {
            db,
            origin,
            webauthn,
            pending: Mutex::default(),
        })
    }

    pub fn origin(&self) -> &str {
        &self.origin
    }

    pub async fn start(
        &self,
        account: &str,
        invitation: Option<&str>,
    ) -> Result<(Value, Zeroizing<String>), AuthError> {
        let account = Uuid::parse_str(account).map_err(|_| Denied)?;
        let (options, ceremony) = if let Some(token) = invitation {
            let hash = digest(token)?;
            sqlx::query!(
                "SELECT a.id FROM staff_accounts a JOIN staff_invitations i ON i.account_id = a.id
                 WHERE a.id = $1 AND a.enabled AND a.role = 'handler'
                   AND i.token_hash = $2 AND i.expires_at > statement_timestamp()
                   AND NOT EXISTS (SELECT 1 FROM staff_passkeys WHERE account_id = a.id)",
                account,
                hash.as_slice()
            )
            .fetch_optional(self.db.pool())
            .await?
            .ok_or(Denied)?;
            let name = account.to_string();
            let (options, state) = self
                .webauthn
                .start_passkey_registration(account, &name, &name, None)
                .map_err(|_| Unavailable)?;
            (serde_json::to_value(options), Ceremony::Enroll(hash, state))
        } else {
            let row = sqlx::query!(
                "SELECT p.credential, p.revision FROM staff_passkeys p
                 JOIN staff_accounts a ON p.account_id = a.id
                 WHERE a.id = $1 AND a.enabled AND a.role = 'handler'",
                account
            )
            .fetch_optional(self.db.pool())
            .await?
            .ok_or(Denied)?;
            let key: Passkey = serde_json::from_str(&row.credential).map_err(|_| Unavailable)?;
            let (options, state) = self
                .webauthn
                .start_passkey_authentication(std::slice::from_ref(&key))
                .map_err(|_| Unavailable)?;
            (
                serde_json::to_value(options),
                Ceremony::SignIn(row.revision, Box::new(key), state),
            )
        };
        let token = random_token()?;
        let mut pending = self.pending.lock().map_err(|_| Unavailable)?;
        pending.retain(|_, entry| entry.started.elapsed() < Duration::from_secs(CHALLENGE_SECONDS));
        if pending.len() >= MAX_PENDING {
            return Err(Unavailable);
        }
        pending.insert(
            digest(&token)?,
            Pending {
                started: Instant::now(),
                account,
                ceremony,
            },
        );
        Ok((options.map_err(|_| Unavailable)?, token))
    }

    pub async fn finish(
        &self,
        challenge: &str,
        response: Value,
    ) -> Result<Zeroizing<String>, AuthError> {
        // Consume before verification. Even a failed attempt cannot reuse the challenge.
        let pending = self
            .pending
            .lock()
            .map_err(|_| Unavailable)?
            .remove(&digest(challenge)?)
            .ok_or(Denied)?;
        if pending.started.elapsed() >= Duration::from_secs(CHALLENGE_SECONDS) {
            return Err(Denied);
        }
        let account = pending.account;
        let (key, invitation, previous) = match pending.ceremony {
            Ceremony::Enroll(hash, state) => {
                let response = serde_json::from_value(response).map_err(|_| Denied)?;
                let key = self
                    .webauthn
                    .finish_passkey_registration(&response, &state)
                    .map_err(|_| Denied)?;
                (key, Some(hash), None)
            }
            Ceremony::SignIn(revision, mut key, state) => {
                let response = serde_json::from_value(response).map_err(|_| Denied)?;
                let result = self
                    .webauthn
                    .finish_passkey_authentication(&response, &state)
                    .map_err(|_| Denied)?;
                key.update_credential(&result).ok_or(Denied)?;
                (*key, None, Some(revision))
            }
        };
        let credential = serde_json::to_string(&key).map_err(|_| Unavailable)?;
        let revision = Uuid::new_v4();
        let mut tx = self.db.pool().begin().await?;
        // Serialize with account suspension and role changes. Recheck after the browser round trip.
        sqlx::query!("SELECT id FROM staff_accounts WHERE id = $1 AND enabled AND role = 'handler' FOR UPDATE", account)
            .fetch_optional(&mut *tx).await?.ok_or(Denied)?;
        if let Some(hash) = invitation {
            sqlx::query!(
                "DELETE FROM staff_invitations WHERE account_id = $1 AND token_hash = $2
                          AND expires_at > statement_timestamp() RETURNING account_id",
                account,
                hash.as_slice()
            )
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(Denied)?;
            let id: &[u8] = key.cred_id().as_ref();
            sqlx::query!(
                "INSERT INTO staff_passkeys (account_id, credential_id, credential, revision)
                          VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING RETURNING account_id",
                account,
                id,
                credential,
                revision
            )
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(Denied)?;
        } else {
            sqlx::query!(
                "UPDATE staff_passkeys SET credential = $1, revision = $2
                          WHERE account_id = $3 AND revision = $4 RETURNING account_id",
                credential,
                revision,
                account,
                previous
            )
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(Denied)?;
        }
        let token = random_token()?;
        let hash = digest(&token)?;
        sqlx::query!("DELETE FROM staff_sessions WHERE account_id = $1 AND expires_at <= statement_timestamp()", account)
            .execute(&mut *tx).await?;
        sqlx::query!(
            "INSERT INTO staff_sessions (account_id, token_hash, expires_at)
                      VALUES ($1, $2, statement_timestamp() + $3::int * interval '1 second')",
            account,
            hash.as_slice(),
            SESSION_SECONDS
        )
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(token)
    }

    pub async fn session(&self, token: &str) -> Result<SessionHash, AuthError> {
        let hash = digest(token)?;
        sqlx::query!(
            "SELECT a.id FROM staff_sessions s JOIN staff_accounts a ON a.id = s.account_id
                      WHERE s.token_hash = $1 AND s.expires_at > statement_timestamp()
                      AND a.enabled AND a.role = 'handler'",
            hash.as_slice()
        )
        .fetch_optional(self.db.pool())
        .await?
        .ok_or(Denied)?;
        Ok(SessionHash(hash))
    }

    pub async fn logout(&self, token: &str) -> Result<(), AuthError> {
        let hash = digest(token)?;
        sqlx::query!(
            "DELETE FROM staff_sessions WHERE token_hash = $1",
            hash.as_slice()
        )
        .execute(self.db.pool())
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::PgPool;

    #[tokio::test]
    async fn only_a_canonical_secure_origin_or_localhost_is_allowed() {
        let db = Database::connect_lazy("postgres://localhost/example").unwrap();
        for bad in [
            "http://example.org",
            "https://example.org/staff",
            "https://example.org?x=1",
            "https://user@example.org",
            "http://localhost.example.org",
        ] {
            assert!(Passkeys::new(db.clone(), bad.into()).is_err());
        }
        assert!(Passkeys::new(db, "https://example.org".into()).is_ok());
    }

    #[sqlx::test]
    async fn only_an_invited_handler_can_start_enrollment(pool: PgPool) {
        let auth = Passkeys::new(pool.clone().into(), "http://localhost:8080".into()).unwrap();
        let account = Uuid::new_v4();
        let id = account.to_string();
        let invitation = random_token().unwrap();
        sqlx::query("INSERT INTO staff_accounts (id, role) VALUES ($1, 'handler')")
            .bind(account)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO staff_invitations VALUES ($1, $2, now() + interval '1 minute')")
            .bind(account)
            .bind(digest(&invitation).unwrap().as_slice())
            .execute(&pool)
            .await
            .unwrap();
        assert!(matches!(auth.start(&id, None).await, Err(Denied)));
        assert!(matches!(
            auth.start(&id, Some(&"a".repeat(64))).await,
            Err(Denied)
        ));
        let (_, token) = auth.start(&id, Some(&invitation)).await.unwrap();
        assert!(matches!(
            auth.finish(&token, Value::Null).await,
            Err(Denied)
        ));
        assert!(auth.pending.lock().unwrap().is_empty());
        let (_, token) = auth.start(&id, Some(&invitation)).await.unwrap();
        auth.pending
            .lock()
            .unwrap()
            .get_mut(&digest(&token).unwrap())
            .unwrap()
            .started -= Duration::from_secs(CHALLENGE_SECONDS);
        assert!(matches!(
            auth.finish(&token, Value::Null).await,
            Err(Denied)
        ));
        sqlx::query("UPDATE staff_invitations SET expires_at = now()")
            .execute(&pool)
            .await
            .unwrap();
        assert!(matches!(
            auth.start(&id, Some(&invitation)).await,
            Err(Denied)
        ));
        sqlx::query("UPDATE staff_accounts SET enabled = false")
            .execute(&pool)
            .await
            .unwrap();
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM staff_invitations")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 0);
    }
}
