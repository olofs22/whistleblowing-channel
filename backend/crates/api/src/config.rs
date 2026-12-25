use std::{
    env,
    net::{Ipv4Addr, SocketAddr},
};

use thiserror::Error;

const DEFAULT_ADDRESS: SocketAddr =
    SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 3000);

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("DATABASE_URL is not set")]
    MissingDatabaseUrl,
    #[error("BIND_ADDRESS is not a valid address, such as 127.0.0.1:3000")]
    InvalidBindAddress,
}

/// Settings from the environment. Has no `Debug`, because the database URL holds a password.
pub struct Config {
    pub bind_address: SocketAddr,
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_values(env::var("BIND_ADDRESS").ok(), env::var("DATABASE_URL").ok())
    }

    fn from_values(
        bind_address: Option<String>,
        database_url: Option<String>,
    ) -> Result<Self, ConfigError> {
        let bind_address = match bind_address {
            Some(text) => text.parse().map_err(|_| ConfigError::InvalidBindAddress)?,
            None => DEFAULT_ADDRESS,
        };
        let database_url = database_url.ok_or(ConfigError::MissingDatabaseUrl)?;
        Ok(Self {
            bind_address,
            database_url,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listens_on_localhost_by_default() {
        let config = Config::from_values(None, Some("postgres://db".into()));
        assert!(config.is_ok_and(|c| c.bind_address == DEFAULT_ADDRESS));
    }

    #[test]
    fn rejects_missing_or_invalid_settings() {
        assert!(matches!(
            Config::from_values(None, None),
            Err(ConfigError::MissingDatabaseUrl)
        ));
        assert!(matches!(
            Config::from_values(Some("nonsense".into()), Some("postgres://db".into())),
            Err(ConfigError::InvalidBindAddress)
        ));
    }
}
