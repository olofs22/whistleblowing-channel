use std::{
    env,
    net::{IpAddr, Ipv4Addr, SocketAddr},
};

use infrastructure::secret_key::{InvalidKey, SecretKey};
use thiserror::Error;

const DEFAULT_ADDRESS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 3000);

/// Never contains a value, because most settings are secret.
#[derive(Debug, PartialEq, Eq, Error)]
pub enum ConfigError {
    #[error("{0} is not set")]
    Missing(&'static str),
    #[error("BIND_ADDRESS is not a valid address, such as 127.0.0.1:3000")]
    InvalidBindAddress,
    #[error("{0} is not valid: {1}")]
    InvalidKey(&'static str, InvalidKey),
    #[error("MASTER_KEY and RECEIPT_CODE_KEY must be different")]
    SameKeys,
}

/// Settings from the environment. Has no `Debug`, because it holds secrets.
pub struct Config {
    pub bind_address: SocketAddr,
    pub database_url: String,
    /// Encrypts the case keys (ADR 0004).
    pub master_key: SecretKey,
    /// Protects the stored form of receipt codes (ADR 0005).
    pub receipt_code_key: SecretKey,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_values(|name| env::var(name).ok())
    }

    fn from_values(get: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let required = |name| get(name).ok_or(ConfigError::Missing(name));
        let key = |name| {
            SecretKey::from_hex(&required(name)?)
                .map_err(|error| ConfigError::InvalidKey(name, error))
        };
        let master_key = key("MASTER_KEY")?;
        let receipt_code_key = key("RECEIPT_CODE_KEY")?;
        if master_key == receipt_code_key {
            return Err(ConfigError::SameKeys);
        }
        Ok(Self {
            bind_address: match get("BIND_ADDRESS") {
                Some(text) => text.parse().map_err(|_| ConfigError::InvalidBindAddress)?,
                None => DEFAULT_ADDRESS,
            },
            database_url: required("DATABASE_URL")?,
            master_key,
            receipt_code_key,
        })
    }
}

/// Migrations need the database, but none of the keys.
pub fn database_url() -> Result<String, ConfigError> {
    env::var("DATABASE_URL").map_err(|_| ConfigError::Missing("DATABASE_URL"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(changes: &[(&str, Option<&str>)]) -> Result<Config, ConfigError> {
        let (key_a, key_b) = ("0a".repeat(32), "0b".repeat(32));
        Config::from_values(|name| {
            if let Some((_, value)) = changes.iter().find(|(changed, _)| *changed == name) {
                return value.map(str::to_owned);
            }
            match name {
                "DATABASE_URL" => Some("postgres://db".to_owned()),
                "MASTER_KEY" => Some(key_a.clone()),
                "RECEIPT_CODE_KEY" => Some(key_b.clone()),
                _ => None,
            }
        })
    }

    #[test]
    fn listens_on_localhost_by_default() {
        assert!(config(&[]).is_ok_and(|c| c.bind_address == DEFAULT_ADDRESS));
    }

    #[test]
    fn rejects_missing_settings() {
        for name in ["DATABASE_URL", "MASTER_KEY", "RECEIPT_CODE_KEY"] {
            assert_eq!(
                config(&[(name, None)]).err(),
                Some(ConfigError::Missing(name))
            );
        }
    }

    #[test]
    fn rejects_invalid_settings() {
        assert_eq!(
            config(&[("BIND_ADDRESS", Some("nonsense"))]).err(),
            Some(ConfigError::InvalidBindAddress)
        );
        let error = config(&[("MASTER_KEY", Some("too short"))]).err().unwrap();
        assert!(matches!(error, ConfigError::InvalidKey("MASTER_KEY", _)));
        assert!(!error.to_string().contains("too short"));
    }

    #[test]
    fn rejects_the_same_key_for_both_purposes() {
        // Written differently, but still the same key.
        for same in [
            "0b".repeat(32),
            "0B".repeat(32),
            format!(" {} ", "0b".repeat(32)),
        ] {
            assert_eq!(
                config(&[("MASTER_KEY", Some(&same))]).err(),
                Some(ConfigError::SameKeys)
            );
        }
    }
}
