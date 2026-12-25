use application::submit_report::{CaseStore, NewCase, PortError};
use uuid::Uuid;

use crate::{
    database::Database,
    encryption::{Field, MasterKey},
};

/// Keeps cases in PostgreSQL. Only ciphertext is sent to the database.
pub struct EncryptedCaseStore {
    database: Database,
    master_key: MasterKey,
}

impl EncryptedCaseStore {
    pub fn new(database: Database, master_key: MasterKey) -> Self {
        Self {
            database,
            master_key,
        }
    }
}

impl CaseStore for EncryptedCaseStore {
    async fn create(&self, case: NewCase) -> Result<(), PortError> {
        let id = Uuid::new_v4();
        let (key, encrypted_key) = self
            .master_key
            .create_case_key(id, case.receipt_code_hash)
            .map_err(PortError::new)?;
        let encrypt = |field, text: Option<&str>| {
            text.map(|text| key.encrypt(field, text))
                .transpose()
                .map_err(PortError::new)
        };
        let what_happened = key
            .encrypt(Field::WhatHappened, case.report.what_happened())
            .map_err(PortError::new)?;
        let where_and_when = encrypt(Field::WhereAndWhen, case.report.where_and_when())?;
        let reporter_identity = encrypt(Field::ReporterIdentity, case.report.reporter_identity())?;

        let mut transaction = self.database.pool().begin().await.map_err(PortError::new)?;
        sqlx::query!(
            "INSERT INTO cases (id, received_on, receipt_code_hash) VALUES ($1, $2, $3)",
            id,
            case.received_on,
            case.receipt_code_hash.0.as_slice(),
        )
        .execute(&mut *transaction)
        .await
        .map_err(PortError::new)?;
        sqlx::query!(
            "INSERT INTO case_keys (case_id, encrypted_key) VALUES ($1, $2)",
            id,
            encrypted_key,
        )
        .execute(&mut *transaction)
        .await
        .map_err(PortError::new)?;
        sqlx::query!(
            "INSERT INTO reports (case_id, what_happened, where_and_when, reporter_identity)
             VALUES ($1, $2, $3, $4)",
            id,
            what_happened,
            where_and_when,
            reporter_identity,
        )
        .execute(&mut *transaction)
        .await
        .map_err(PortError::new)?;
        transaction.commit().await.map_err(PortError::new)
    }
}
