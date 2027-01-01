use application::{
    follow_up::{AddedMessage, Message, ReporterCases, StoredCase},
    handler::{AssignedCases, CaseAccess, HandlerCase, HandlerCases, SessionHash},
    ports::{PortError, ReceiptCodeHash},
    submit_report::{CaseStore, NewCase},
};
use chrono::NaiveDate;
use domain::message::{Author, MAX_REPORTER_MESSAGES, MessageText};
use domain::report::Report;
use uuid::Uuid;

use crate::{
    database::Database,
    encryption::{CaseKey, Field, MasterKey},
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
    async fn assigned(&self, session: &SessionHash) -> Result<AssignedCases, PortError> {
        // A missing key or an impossible date must show up as a damaged case. It must not hide the case or fail the query.
        let rows = sqlx::query!(
            r#"SELECT a.role, a.id AS actor, x.account_id AS assigned_to, x.case_id AS assigned_case,
                    c.id, c.receipt_code_hash, k.encrypted_key AS "encrypted_key?",
                    CASE WHEN c.received_on BETWEEN '1900-01-01' AND '9999-12-31'
                         THEN c.received_on END AS "received_on?"
             FROM staff_sessions s JOIN staff_accounts a ON a.id=s.account_id
             JOIN case_assignments x ON x.account_id=a.id JOIN cases c ON c.id=x.case_id
             LEFT JOIN case_keys k ON k.case_id=c.id
             WHERE s.token_hash=$1 AND s.expires_at>statement_timestamp() AND a.enabled
             ORDER BY c.received_on, c.id"#,
            session.0.as_slice()
        )
        .fetch_all(self.database.pool())
        .await
        .map_err(PortError::new)?;
        let mut cases = AssignedCases {
            readable: Vec::new(),
            damaged: Vec::new(),
        };
        for row in rows {
            let access = CaseAccess {
                is_handler: row.role == "handler",
                actor: row.actor,
                assigned_to: row.assigned_to,
                assigned_case: row.assigned_case,
            };
            if access.allows(row.id) {
                let checked = || {
                    let received_on = row
                        .received_on
                        .ok_or_else(|| PortError::new("the received date is out of range"))?;
                    let encrypted_key = row
                        .encrypted_key
                        .ok_or_else(|| PortError::new("the case key is missing"))?;
                    self.master_key
                        .open_case_key(
                            row.id,
                            stored_hash(row.receipt_code_hash)?,
                            received_on,
                            &encrypted_key,
                        )
                        .map_err(PortError::new)?;
                    Ok(received_on)
                };
                match checked() {
                    Ok(received_on) => cases.readable.push((row.id, received_on)),
                    Err(error) => cases.damaged.push((row.id, error)),
                }
            }
        }
        Ok(cases)
    }

    async fn reply(
        &self,
        session: &SessionHash,
        case_id: Uuid,
        text: MessageText,
        today: NaiveDate,
    ) -> Result<bool, PortError> {
        let mut tx = self.database.pool().begin().await.map_err(PortError::new)?;
        let Some(row) =
            sqlx::query!(
            "SELECT a.role, a.id AS actor, x.account_id AS assigned_to, x.case_id AS assigned_case,
                    c.received_on, c.receipt_code_hash, k.encrypted_key
             FROM staff_sessions s JOIN staff_accounts a ON a.id=s.account_id
             JOIN case_assignments x ON x.account_id=a.id JOIN cases c ON c.id=x.case_id
             JOIN case_keys k ON k.case_id=c.id
             WHERE s.token_hash=$1 AND s.expires_at>statement_timestamp() AND a.enabled AND c.id=$2
             FOR UPDATE OF c FOR SHARE OF a,s,x", session.0.as_slice(),case_id
        )
            .fetch_optional(&mut *tx)
            .await
            .map_err(PortError::new)?
        else {
            return Ok(false);
        };
        let access = CaseAccess {
            is_handler: row.role == "handler",
            actor: row.actor,
            assigned_to: row.assigned_to,
            assigned_case: row.assigned_case,
        };
        if !access.allows(case_id) {
            return Ok(false);
        }
        let message = Message {
            author: Author::CaseHandler,
            text,
            sent_on: today,
        };
        append_message(
            &mut tx,
            &self.master_key,
            case_id,
            stored_hash(row.receipt_code_hash)?,
            row.received_on,
            &row.encrypted_key,
            message,
        )
        .await?;
        tx.commit().await.map_err(PortError::new)?;
        Ok(true)
    }

    async fn read_case(
        &self,
        session: &SessionHash,
        case_id: Uuid,
    ) -> Result<Option<HandlerCase>, PortError> {
        let mut tx = self.database.pool().begin().await.map_err(PortError::new)?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await
            .map_err(PortError::new)?;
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
        .fetch_optional(&mut *tx)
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
        let Some((mut view, key)) = access.open(case_id, || {
            let hash = stored_hash(row.receipt_code_hash)?;
            let key = self
                .master_key
                .open_case_key(case_id, hash, row.received_on, &row.encrypted_key)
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
            Ok((row.received_on, report, key))
        })?
        else {
            return Ok(None);
        };
        view.messages = read_messages(&mut *tx, case_id, &key).await?;
        tx.commit().await.map_err(PortError::new)?;
        Ok(Some(view))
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

        let messages = read_messages(self.database.pool(), case.id, &key).await?;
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
        let result = append_message(
            &mut transaction,
            &self.master_key,
            case.id,
            code,
            case.received_on,
            &case.encrypted_key,
            message,
        )
        .await?;
        transaction.commit().await.map_err(PortError::new)?;
        Ok(result)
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

async fn read_messages<'a>(
    db: impl sqlx::Executor<'a, Database = sqlx::Postgres>,
    id: Uuid,
    key: &CaseKey,
) -> Result<Vec<Message>, PortError> {
    sqlx::query!(
        "SELECT number, author, sent_on, body FROM messages WHERE case_id = $1 ORDER BY number",
        id,
    )
    .fetch_all(db)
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
    .collect::<Result<_, PortError>>()
}

// Both writers hold the same cases row lock until the insert commits.
async fn append_message(
    transaction: &mut sqlx::PgConnection,
    master_key: &MasterKey,
    id: Uuid,
    code: ReceiptCodeHash,
    received_on: NaiveDate,
    encrypted_key: &[u8],
    message: Message,
) -> Result<AddedMessage, PortError> {
    let existing = sqlx::query!(
            r#"SELECT COALESCE(MAX(number), 0) AS "last!", COUNT(*) FILTER (WHERE author = 'reporter') AS "from_reporter!"
             FROM messages WHERE case_id = $1"#,
            id,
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
    let body = master_key
        .open_case_key(id, code, received_on, encrypted_key)
        .and_then(|key| key.encrypt(field, message.text.as_str()))
        .map_err(PortError::new)?;
    sqlx::query!(
        "INSERT INTO messages (case_id, number, author, sent_on, body) VALUES ($1, $2, $3, $4, $5)",
        id,
        number,
        author_to_column(message.author),
        message.sent_on,
        body,
    )
    .execute(&mut *transaction)
    .await
    .map_err(PortError::new)?;

    Ok(AddedMessage::Added)
}
fn stored_hash(bytes: Vec<u8>) -> Result<ReceiptCodeHash, PortError> {
    Ok(ReceiptCodeHash(bytes.try_into().map_err(|_| {
        PortError::new("invalid receipt code hash length")
    })?))
}
