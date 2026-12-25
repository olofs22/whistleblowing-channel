//! Ports that several use cases depend on.

use chrono::NaiveDate;
use domain::receipt_code::ReceiptCode;
use thiserror::Error;

pub trait Clock: Send + Sync {
    /// The current date in Swedish time.
    fn today(&self) -> NaiveDate;
}

/// Identifies a receipt code without revealing it. Safe to store.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ReceiptCodeHash(pub [u8; 32]);

pub trait ReceiptCodes: Send + Sync {
    fn generate(&self) -> Result<ReceiptCode, PortError>;
    fn hash(&self, code: &ReceiptCode) -> ReceiptCodeHash;
}

/// Something outside the application failed. The cause must not contain anything confidential.
#[derive(Debug, Error)]
#[error("{0}")]
pub struct PortError(#[source] Box<dyn std::error::Error + Send + Sync>);

impl PortError {
    pub fn new(cause: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Self {
        Self(cause.into())
    }
}
