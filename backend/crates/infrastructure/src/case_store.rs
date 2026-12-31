use application::{
    follow_up::{AddedMessage, Message, ReporterCases, StoredCase},
    handler::{CaseAccess, HandlerCase, HandlerCases, SessionHash},
    ports::{PortError, ReceiptCodeHash},
    submit_report::{CaseStore, NewCase},
};
use domain::message::{Author, MAX_REPORTER_MESSAGES, MessageText};
use domain::report::Report;
use uuid::Uuid;

use crate::{
    database::Database,
    encryption::{Field, MasterKey},
};

/// Keeps cases in PostgreSQL. Only ciphertext is sent to the database.
#[derive(Clone)]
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
            .create_case_key(id, case.receipt_code_hash, case.received_on)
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

impl HandlerCases for EncryptedCaseStore {
    async fn read_case(
        &self,
        session: &SessionHash,
        case_id: Uuid,
    ) -> Result<Option<HandlerCase>, PortError> {
        let Some(row) = sqlx::query!(
            r#"SELECT a.role, x.account_id AS assigned_to, a.id AS actor, x.case_id AS assigned_case,
                      c.received_on, c.receipt_code_hash, k.encrypted_key,
                      r.what_happened, r.where_and_when, r.reporter_identity
               FROM staff_sessions s
               JOIN staff_accounts a ON a.id = s.account_id
               JOIN case_assignments x ON x.account_id = a.id
               JOIN cases c ON c.id = x.case_id
               JOIN case_keys k ON k.case_id = c.id
               JOIN reports r ON r.case_id = c.id
               WHERE s.token_hash = $1 AND s.expires_at > statement_timestamp()
                 AND a.enabled AND c.id = $2"#,
            session.0.as_slice(),
            case_id,
        )
        .fetch_optional(self.database.pool())
        .await
        .map_err(PortError::new)?
        else {
            return Ok(None);
        };

        let access = CaseAccess {
            is_handler: row.role == "handler",
            actor: row.actor,
            assigned_to: row.assigned_to,
            assigned_case: row.assigned_case,
        };
        access.open(case_id, || {
            let hash = row
                .receipt_code_hash
                .try_into()
                .map_err(|_| PortError::new("invalid receipt code hash length"))?;
            let key = self
                .master_key
                .open_case_key(
                    case_id,
                    ReceiptCodeHash(hash),
                    row.received_on,
                    &row.encrypted_key,
                )
                .map_err(PortError::new)?;
            let optional = |field, data: Option<Vec<u8>>| {
                data.map(|bytes| key.decrypt(field, &bytes))
                    .transpose()
                    .map_err(PortError::new)
            };
            let what = key
                .decrypt(Field::WhatHappened, &row.what_happened)
                .map_err(PortError::new)?;
            let place = optional(Field::WhereAndWhen, row.where_and_when)?;
            let identity = optional(Field::ReporterIdentity, row.reporter_identity)?;
            let report = Report::new(
                &what,
                place.as_ref().map(|s| s.as_str()),
                identity.as_ref().map(|s| s.as_str()),
            )
            .map_err(PortError::new)?;
            Ok((row.received_on, report))
        })
    }
}

impl ReporterCases for EncryptedCaseStore {
    async fn find(&self, code: ReceiptCodeHash) -> Result<Option<StoredCase>, PortError> {
        let Some(case) = sqlx::query!(
            "SELECT id, received_on, encrypted_key
             FROM cases JOIN case_keys ON case_id = id
             WHERE receipt_code_hash = $1",
            code.0.as_slice(),
        )
        .fetch_optional(self.database.pool())
        .await
        .map_err(PortError::new)?
        else {
            return Ok(None);
        };
        let key = self
            .master_key
            .open_case_key(case.id, code, case.received_on, &case.encrypted_key)
            .map_err(PortError::new)?;

        let messages = sqlx::query!(
            "SELECT number, author, sent_on, body FROM messages WHERE case_id = $1 ORDER BY number",
            case.id,
        )
        .fetch_all(self.database.pool())
        .await
        .map_err(PortError::new)?
        .into_iter()
        .map(|row| {
            let author = author_from_column(&row.author)?;
            let field = Field::Message {
                author,
                number: row.number,
                sent_on: row.sent_on,
            };
            let text = key.decrypt(field, &row.body).map_err(PortError::new)?;
            Ok(Message {
                author,
                sent_on: row.sent_on,
                text: MessageText::new(&text).map_err(PortError::new)?,
            })
        })
        .collect::<Result<_, PortError>>()?;

        Ok(Some(StoredCase {
            received_on: case.received_on,
            messages,
        }))
    }

    async fn add_message(
        &self,
        code: ReceiptCodeHash,
        message: Message,
    ) -> Result<AddedMessage, PortError> {
        let mut transaction = self.database.pool().begin().await.map_err(PortError::new)?;
        // The lock makes simultaneous messages in the same case wait, so that they get different numbers and cannot
        // pass the limit together.
        let Some(case) = sqlx::query!(
            "SELECT id, received_on, encrypted_key
             FROM cases JOIN case_keys ON case_id = id
             WHERE receipt_code_hash = $1
             FOR UPDATE OF cases",
            code.0.as_slice(),
        )
        .fetch_optional(&mut *transaction)
        .await
        .map_err(PortError::new)?
        else {
            return Ok(AddedMessage::CaseNotFound);
        };
        let existing = sqlx::query!(
            r#"SELECT COALESCE(MAX(number), 0) AS "last!", COUNT(*) FILTER (WHERE author = 'reporter') AS "from_reporter!"
             FROM messages WHERE case_id = $1"#,
            case.id,
        )
        .fetch_one(&mut *transaction)
        .await
        .map_err(PortError::new)?;
        if message.author == Author::Reporter && existing.from_reporter >= MAX_REPORTER_MESSAGES {
            return Ok(AddedMessage::CaseFull);
        }
        let number = existing.last + 1;

        let field = Field::Message {
            author: message.author,
            number,
            sent_on: message.sent_on,
        };
        let body = self
            .master_key
            .open_case_key(case.id, code, case.received_on, &case.encrypted_key)
            .and_then(|key| key.encrypt(field, message.text.as_str()))
            .map_err(PortError::new)?;
        sqlx::query!(
            "INSERT INTO messages (case_id, number, author, sent_on, body) VALUES ($1, $2, $3, $4, $5)",
            case.id,
            number,
            author_to_column(message.author),
            message.sent_on,
            body,
        )
        .execute(&mut *transaction)
        .await
        .map_err(PortError::new)?;
        transaction.commit().await.map_err(PortError::new)?;
        Ok(AddedMessage::Added)
    }
}

const fn author_to_column(author: Author) -> &'static str {
    match author {
        Author::Reporter => "reporter",
        Author::CaseHandler => "case_handler",
    }
}

fn author_from_column(text: &str) -> Result<Author, PortError> {
    match text {
        "reporter" => Ok(Author::Reporter),
        "case_handler" => Ok(Author::CaseHandler),
        _ => Err(PortError::new("unknown author of a message")),
    }
}
