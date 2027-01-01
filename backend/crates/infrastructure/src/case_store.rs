use application::{
    follow_up::{AddedMessage, Message, ReporterCases, StoredCase, case_dates},
    handler::{AssignedCases, CaseAccess, HandlerCase, HandlerCases, SessionHash},
    ports::{PortError, ReceiptCodeHash},
    submit_report::{CaseStore, NewCase},
};
use chrono::NaiveDate;
use domain::message::{Author, MAX_REPORTER_MESSAGES, MessageKind, MessageText};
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
        let ids: Vec<Uuid> = rows.iter().map(|row| row.id).collect();
        let stored = stored_messages(self.database.pool(), &ids).await?;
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
                    let key = self
                        .master_key
                        .open_case_key(
                            row.id,
                            stored_hash(row.receipt_code_hash)?,
                            received_on,
                            &encrypted_key,
                        )
                        .map_err(PortError::new)?;
                    let messages = open_messages(
                        &key,
                        stored.iter().filter(|message| message.case_id == row.id),
                    )?;
                    Ok(case_dates(received_on, &messages))
                };
                match checked() {
                    Ok(dates) => cases.readable.push((row.id, dates)),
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
        kind: MessageKind,
        text: MessageText,
        today: NaiveDate,
    ) -> Result<AddedMessage, PortError> {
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
            return Ok(AddedMessage::CaseNotFound);
        };
        let access = CaseAccess {
            is_handler: row.role == "handler",
            actor: row.actor,
            assigned_to: row.assigned_to,
            assigned_case: row.assigned_case,
        };
        if !access.allows(case_id) {
            return Ok(AddedMessage::CaseNotFound);
        }
        let message = Message {
            author: Author::CaseHandler,
            kind,
            text,
            sent_on: today,
        };
        let result = append_message(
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
        Ok(result)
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
        let Some((report, key)) = access.open(case_id, || {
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
            Ok((report, key))
        })?
        else {
            return Ok(None);
        };
        let messages = open_messages(&key, stored_messages(&mut *tx, &[case_id]).await?.iter())?;
        tx.commit().await.map_err(PortError::new)?;
        Ok(Some(HandlerCase {
            report,
            dates: case_dates(row.received_on, &messages),
            messages,
        }))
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

        let messages = open_messages(
            &key,
            stored_messages(self.database.pool(), &[case.id])
                .await?
                .iter(),
        )?;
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

const fn kind_to_column(kind: MessageKind) -> &'static str {
    match kind {
        MessageKind::Message => "message",
        MessageKind::Acknowledgement => "acknowledgement",
        MessageKind::Feedback => "feedback",
    }
}

fn kind_from_column(text: &str) -> Result<MessageKind, PortError> {
    match text {
        "message" => Ok(MessageKind::Message),
        "acknowledgement" => Ok(MessageKind::Acknowledgement),
        "feedback" => Ok(MessageKind::Feedback),
        _ => Err(PortError::new("unknown kind of message")),
    }
}

struct StoredMessage {
    case_id: Uuid,
    number: i32,
    author: String,
    kind: String,
    /// `None` when it is out of range.
    sent_on: Option<NaiveDate>,
    body: Vec<u8>,
}

/// Oldest first within each case. An impossible date must not fail the query, because it would hide the other cases.
async fn stored_messages<'a>(
    db: impl sqlx::Executor<'a, Database = sqlx::Postgres>,
    cases: &[Uuid],
) -> Result<Vec<StoredMessage>, PortError> {
    sqlx::query_as!(
        StoredMessage,
        r#"SELECT case_id, number, author, kind, body,
                CASE WHEN sent_on BETWEEN '1900-01-01' AND '9999-12-31' THEN sent_on END AS sent_on
         FROM messages WHERE case_id = ANY($1) ORDER BY case_id, number"#,
        cases,
    )
    .fetch_all(db)
    .await
    .map_err(PortError::new)
}

/// Needs every message of one case, oldest first. The numbers count from 1 without gaps, so a missing message is noticed
/// unless it was the last one.
fn open_messages<'a>(
    key: &CaseKey,
    stored: impl Iterator<Item = &'a StoredMessage>,
) -> Result<Vec<Message>, PortError> {
    (1..)
        .zip(stored)
        .map(|(expected, message)| {
            if message.number != expected {
                return Err(PortError::new("a message is missing"));
            }
            let sent_on = message
                .sent_on
                .ok_or_else(|| PortError::new("the date of a message is out of range"))?;
            let author = author_from_column(&message.author)?;
            let kind = kind_from_column(&message.kind)?;
            let field = Field::Message {
                author,
                kind,
                number: message.number,
                sent_on,
            };
            let text = key.decrypt(field, &message.body).map_err(PortError::new)?;
            Ok(Message {
                author,
                kind,
                sent_on,
                text: MessageText::new(&text).map_err(PortError::new)?,
            })
        })
        .collect()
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
            r#"SELECT COALESCE(MAX(number), 0) AS "last!", COUNT(*) FILTER (WHERE author = 'reporter') AS "from_reporter!",
                    COUNT(*) FILTER (WHERE kind = 'acknowledgement') AS "acknowledgements!"
             FROM messages WHERE case_id = $1"#,
            id,
        )
        .fetch_one(&mut *transaction)
        .await
        .map_err(PortError::new)?;
    if message.author == Author::Reporter && existing.from_reporter >= MAX_REPORTER_MESSAGES {
        return Ok(AddedMessage::CaseFull);
    }
    if message.kind == MessageKind::Acknowledgement && existing.acknowledgements > 0 {
        return Ok(AddedMessage::AlreadyAcknowledged);
    }
    let number = existing.last + 1;

    let field = Field::Message {
        author: message.author,
        kind: message.kind,
        number,
        sent_on: message.sent_on,
    };
    let body = master_key
        .open_case_key(id, code, received_on, encrypted_key)
        .and_then(|key| key.encrypt(field, message.text.as_str()))
        .map_err(PortError::new)?;
    sqlx::query!(
        "INSERT INTO messages (case_id, number, author, kind, sent_on, body) VALUES ($1, $2, $3, $4, $5, $6)",
        id,
        number,
        author_to_column(message.author),
        kind_to_column(message.kind),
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
