//! Needs a PostgreSQL server in `DATABASE_URL`. Every test gets its own database.

// Clippy only recognizes test functions, not the helpers around them.
#![allow(clippy::unwrap_used)]

use application::{
    follow_up::{AddedMessage, Message, ReporterCases},
    handler::{HandlerCases, SessionHash},
    ports::ReceiptCodeHash,
    submit_report::{CaseStore, NewCase},
};
use domain::{
    message::{Author, MAX_REPORTER_MESSAGES, MessageKind, MessageText},
    report::Report,
};
use infrastructure::{
    case_store::EncryptedCaseStore,
    database::Database,
    encryption::{Field, MasterKey},
    secret_key::SecretKey,
};
use sqlx::PgPool;
use uuid::Uuid;

fn master_key() -> MasterKey {
    MasterKey::new(SecretKey::from_hex(&"01".repeat(32)).unwrap())
}

fn case(hash: u8, report: Report) -> NewCase {
    NewCase {
        received_on: "2027-01-10".parse().unwrap(),
        receipt_code_hash: ReceiptCodeHash([hash; 32]),
        report,
    }
}

type StoredReport = (Uuid, Vec<u8>, Vec<u8>, Option<Vec<u8>>, Option<Vec<u8>>);

async fn stored_report(pool: &PgPool) -> StoredReport {
    sqlx::query_as(
        "SELECT case_id, encrypted_key, what_happened, where_and_when, reporter_identity
         FROM reports JOIN case_keys USING (case_id)",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test]
async fn stores_only_ciphertext_that_the_master_key_can_open(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    let report = Report::new("Bribes", Some("The warehouse"), Some("Kim")).unwrap();
    store.create(case(1, report)).await.unwrap();

    let (id, key, what, place, name) = stored_report(&pool).await;
    let (place, name) = (place.unwrap(), name.unwrap());
    for (stored, text) in [(&what, "Bribes"), (&place, "The warehouse"), (&name, "Kim")] {
        assert!(
            !stored
                .windows(text.len())
                .any(|part| part == text.as_bytes())
        );
    }

    let key = master_key()
        .open_case_key(
            id,
            ReceiptCodeHash([1; 32]),
            "2027-01-10".parse().unwrap(),
            &key,
        )
        .unwrap();
    let open = |field, data: &[u8]| key.decrypt(field, data).unwrap().to_string();
    assert_eq!(open(Field::WhatHappened, &what), "Bribes");
    assert_eq!(open(Field::WhereAndWhen, &place), "The warehouse");
    assert_eq!(open(Field::ReporterIdentity, &name), "Kim");
}

#[sqlx::test]
async fn texts_that_were_not_given_are_not_stored(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    let report = Report::new("Bribes", None, None).unwrap();
    store.create(case(1, report)).await.unwrap();

    let (_, _, _, place, name) = stored_report(&pool).await;
    assert_eq!((place, name), (None, None));
}

#[sqlx::test]
async fn a_failed_case_leaves_nothing_behind(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    let report = Report::new("Bribes", None, None).unwrap();
    sqlx::query("DROP TABLE reports")
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.create(case(1, report)).await.is_err());

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM cases")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}

#[sqlx::test]
async fn deleting_a_case_deletes_its_key_and_report(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    let report = Report::new("Bribes", None, None).unwrap();
    store.create(case(1, report)).await.unwrap();
    sqlx::query("DELETE FROM cases")
        .execute(&pool)
        .await
        .unwrap();

    let left: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM case_keys) + (SELECT count(*) FROM reports)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(left, 0);
}

fn message(author: Author, text: &str) -> Message {
    Message {
        author,
        kind: MessageKind::Message,
        sent_on: "2027-01-15".parse().unwrap(),
        text: MessageText::new(text).unwrap(),
    }
}

async fn store_with_cases(pool: &PgPool) -> EncryptedCaseStore {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    for hash in [1, 2] {
        let report = Report::new("Bribes", None, None).unwrap();
        store.create(case(hash, report)).await.unwrap();
    }
    store
}

#[sqlx::test]
async fn messages_are_encrypted_and_belong_to_one_case(pool: PgPool) {
    let store = store_with_cases(&pool).await;
    let code = ReceiptCodeHash([1; 32]);
    let messages = [
        message(Author::Reporter, "The warehouse"),
        message(Author::CaseHandler, "Which one?"),
    ];
    for message in &messages {
        assert_eq!(
            store.add_message(code, message.clone()).await.unwrap(),
            AddedMessage::Added
        );
    }

    let found = store.find(code).await.unwrap().unwrap();
    assert_eq!(found.received_on, "2027-01-10".parse().unwrap());
    assert_eq!(found.messages, messages);
    let other = store.find(ReceiptCodeHash([2; 32])).await.unwrap().unwrap();
    assert!(other.messages.is_empty());

    let bodies: Vec<Vec<u8>> = sqlx::query_scalar("SELECT body FROM messages")
        .fetch_all(&pool)
        .await
        .unwrap();
    for body in bodies {
        assert!(!body.windows(9).any(|part| part == b"warehouse"));
    }
}

#[sqlx::test]
async fn an_unknown_code_finds_and_stores_nothing(pool: PgPool) {
    let store = store_with_cases(&pool).await;
    let code = ReceiptCodeHash([3; 32]);
    assert!(store.find(code).await.unwrap().is_none());
    let sent = store
        .add_message(code, message(Author::Reporter, "Hi"))
        .await;
    assert_eq!(sent.unwrap(), AddedMessage::CaseNotFound);
}

#[sqlx::test]
async fn simultaneous_messages_are_all_kept(pool: PgPool) {
    let store = store_with_cases(&pool).await;
    let code = ReceiptCodeHash([1; 32]);
    let sending: Vec<_> = (0..5)
        .map(|n| {
            let store = store.clone();
            let message = message(Author::Reporter, &format!("Message {n}"));
            tokio::spawn(async move { store.add_message(code, message).await })
        })
        .collect();
    for task in sending {
        assert_eq!(task.await.unwrap().unwrap(), AddedMessage::Added);
    }
    assert_eq!(store.find(code).await.unwrap().unwrap().messages.len(), 5);
}

#[sqlx::test]
async fn a_case_that_was_changed_in_the_database_is_not_shown(pool: PgPool) {
    let store = store_with_cases(&pool).await;
    let code = ReceiptCodeHash([1; 32]);
    let sent = message(Author::Reporter, "Hi");
    store.add_message(code, sent.clone()).await.unwrap();
    for (change, undo) in [
        (
            "UPDATE messages SET author = 'case_handler'",
            "UPDATE messages SET author = 'reporter'",
        ),
        (
            "UPDATE messages SET sent_on = sent_on + 1",
            "UPDATE messages SET sent_on = sent_on - 1",
        ),
        (
            "UPDATE cases SET received_on = received_on + 1",
            "UPDATE cases SET received_on = received_on - 1",
        ),
    ] {
        sqlx::query(change).execute(&pool).await.unwrap();
        assert!(store.find(code).await.is_err(), "{change}");
        sqlx::query(undo).execute(&pool).await.unwrap();
        assert!(store.find(code).await.is_ok(), "{undo}");
    }

    sqlx::query("UPDATE cases SET received_on = received_on + 1")
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.add_message(code, sent).await.is_err());
}

#[sqlx::test]
async fn a_reporter_cannot_fill_a_case_without_limit(pool: PgPool) {
    let store = store_with_cases(&pool).await;
    let code = ReceiptCodeHash([1; 32]);
    // Only counted, never read, so the content does not matter. One place is left.
    sqlx::query(
        "INSERT INTO messages (case_id, number, author, sent_on, body)
         SELECT id, number, 'reporter', received_on, ''
         FROM cases, generate_series(1, $2) AS number WHERE receipt_code_hash = $1",
    )
    .bind(code.0.as_slice())
    .bind(i32::try_from(MAX_REPORTER_MESSAGES).unwrap() - 1)
    .execute(&pool)
    .await
    .unwrap();

    let sending: Vec<_> = (0..5)
        .map(|_| {
            let store = store.clone();
            tokio::spawn(async move {
                store
                    .add_message(code, message(Author::Reporter, "Hi"))
                    .await
            })
        })
        .collect();
    let mut added = 0;
    for task in sending {
        match task.await.unwrap().unwrap() {
            AddedMessage::Added => added += 1,
            other => assert_eq!(other, AddedMessage::CaseFull),
        }
    }
    assert_eq!(added, 1);

    let answer = store
        .add_message(code, message(Author::CaseHandler, "Hi"))
        .await;
    assert_eq!(answer.unwrap(), AddedMessage::Added);
    let other_case = store
        .add_message(ReceiptCodeHash([2; 32]), message(Author::Reporter, "Hi"))
        .await;
    assert_eq!(other_case.unwrap(), AddedMessage::Added);
}

/// Someone who can write to the database, but has no keys, tries to open a case with the code of their own case.
#[sqlx::test]
async fn a_receipt_code_cannot_be_moved_to_another_case(pool: PgPool) {
    let store = store_with_cases(&pool).await;
    let (victim, own) = (ReceiptCodeHash([1; 32]), ReceiptCodeHash([2; 32]));
    let secret = message(Author::Reporter, "Hi");
    store.add_message(victim, secret).await.unwrap();
    for (from, to) in [(own, [3; 32]), (victim, own.0)] {
        sqlx::query("UPDATE cases SET receipt_code_hash = $2 WHERE receipt_code_hash = $1")
            .bind(from.0.as_slice())
            .bind(to.as_slice())
            .execute(&pool)
            .await
            .unwrap();
    }
    assert!(store.find(own).await.is_err());
    let sent = store
        .add_message(own, message(Author::Reporter, "Hi"))
        .await;
    assert!(sent.is_err());
}

async fn staff_session(pool: &PgPool, role: &str, hash: u8, id: Uuid) -> SessionHash {
    let actor = Uuid::new_v4();
    let session = SessionHash([hash; 32]);
    sqlx::query("INSERT INTO staff_accounts (id, role) VALUES ($1, $2)")
        .bind(actor)
        .bind(role)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO staff_sessions VALUES ($1, $2, now() + interval '1 hour')")
        .bind(session.0.as_slice())
        .bind(actor)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO case_assignments (case_id, account_id) VALUES ($1, $2)")
        .bind(id)
        .bind(actor)
        .execute(pool)
        .await
        .unwrap();
    session
}

#[sqlx::test]
async fn only_the_assigned_handler_can_open_a_report(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    let report = Report::new("Bribes", Some("The warehouse"), Some("Kim")).unwrap();
    store.create(case(1, report.clone())).await.unwrap();
    let id = stored_report(&pool).await.0;
    store
        .create(case(2, Report::new("Other", None, None).unwrap()))
        .await
        .unwrap();
    let other: Uuid = sqlx::query_scalar("SELECT id FROM cases WHERE id <> $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let handler = staff_session(&pool, "handler", 10, id).await;
    let colleague = staff_session(&pool, "handler", 11, other).await;
    let admin = staff_session(&pool, "administrator", 12, id).await;

    let view = store.read_case(&handler, id).await.unwrap().unwrap();
    assert!(view.report == report);
    assert_eq!(view.dates.received.to_string(), "2027-01-10");
    let other_view = store.read_case(&colleague, other).await.unwrap().unwrap();
    assert!(other_view.report.reporter_identity().is_none());
    assert!(other_view.report.where_and_when().is_none());

    for session in [&admin, &colleague, &SessionHash([0; 32])] {
        assert!(store.read_case(session, id).await.unwrap().is_none());
    }
    assert!(
        store
            .read_case(&handler, Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
    sqlx::query("DELETE FROM case_assignments WHERE case_id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.read_case(&handler, id).await.unwrap().is_none());
}

#[sqlx::test]
async fn expired_and_revoked_sessions_stop_working(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    store
        .create(case(1, Report::new("Bribes", None, None).unwrap()))
        .await
        .unwrap();
    let id = stored_report(&pool).await.0;
    let session = staff_session(&pool, "handler", 1, id).await;
    sqlx::query("UPDATE staff_sessions SET expires_at = now()")
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.read_case(&session, id).await.unwrap().is_none());

    for change in [
        "UPDATE staff_accounts SET enabled = false",
        "UPDATE staff_accounts SET role = 'administrator'",
    ] {
        let session = staff_session(&pool, "handler", 2, id).await;
        assert!(store.read_case(&session, id).await.unwrap().is_some());
        sqlx::query(change).execute(&pool).await.unwrap();
        sqlx::query("UPDATE staff_accounts SET role = 'handler', enabled = true")
            .execute(&pool)
            .await
            .unwrap();
        assert!(store.read_case(&session, id).await.unwrap().is_none());
        let remaining: i64 = sqlx::query_scalar("SELECT count(*) FROM case_assignments")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(remaining, 0);
    }
}

#[sqlx::test]
async fn handler_read_rejects_a_changed_date_before_using_deadlines(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    store
        .create(case(1, Report::new("Bribes", None, None).unwrap()))
        .await
        .unwrap();
    let id = stored_report(&pool).await.0;
    let session = staff_session(&pool, "handler", 1, id).await;
    sqlx::query("UPDATE cases SET received_on = received_on + 1")
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.read_case(&session, id).await.is_err());
}

#[sqlx::test]
async fn a_damaged_case_does_not_hide_the_others(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    store
        .create(case(1, Report::new("Intact", None, None).unwrap()))
        .await
        .unwrap();
    let intact = stored_report(&pool).await.0;
    store
        .create(case(2, Report::new("Damaged", None, None).unwrap()))
        .await
        .unwrap();
    let damaged: Uuid = sqlx::query_scalar("SELECT id FROM cases WHERE id <> $1")
        .bind(intact)
        .fetch_one(&pool)
        .await
        .unwrap();
    let session = staff_session(&pool, "handler", 1, intact).await;
    sqlx::query("INSERT INTO case_assignments SELECT $1, account_id FROM staff_sessions")
        .bind(damaged)
        .execute(&pool)
        .await
        .unwrap();
    for damage in [
        "UPDATE cases SET received_on = received_on + 1 WHERE id = $1",
        "UPDATE cases SET received_on = 'infinity' WHERE id = $1",
        "DELETE FROM case_keys WHERE case_id = $1",
    ] {
        sqlx::query(damage)
            .bind(damaged)
            .execute(&pool)
            .await
            .unwrap();
        let assigned = store.assigned(&session).await.unwrap();
        assert_eq!(assigned.readable.len(), 1, "{damage}");
        assert_eq!(assigned.readable[0].0, intact);
        assert_eq!(assigned.damaged.len(), 1, "{damage}");
        assert_eq!(assigned.damaged[0].0, damaged);
    }
}

#[sqlx::test]
async fn dashboard_and_replies_require_a_current_assignment(pool: PgPool) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    store
        .create(case(1, Report::new("First", None, None).unwrap()))
        .await
        .unwrap();
    let id = stored_report(&pool).await.0;
    store
        .create(case(2, Report::new("Second", None, None).unwrap()))
        .await
        .unwrap();
    let other: Uuid = sqlx::query_scalar("SELECT id FROM cases WHERE id <> $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    let handler = staff_session(&pool, "handler", 1, id).await;
    let admin = staff_session(&pool, "administrator", 2, id).await;
    let colleague = staff_session(&pool, "handler", 3, other).await;
    let today = "2027-01-11".parse().unwrap();
    let text = || MessageText::new("Thank you").unwrap();
    let assigned = store.assigned(&handler).await.unwrap();
    assert_eq!(assigned.readable.len(), 1);
    assert_eq!(assigned.readable[0].0, id);
    assert!(assigned.damaged.is_empty());
    assert!(store.assigned(&admin).await.unwrap().readable.is_empty());
    for denied in [&admin, &colleague, &SessionHash([0; 32])] {
        for kind in [
            MessageKind::Message,
            MessageKind::Acknowledgement,
            MessageKind::Feedback,
        ] {
            let sent = store.reply(denied, id, kind, text(), today).await;
            assert_eq!(sent.unwrap(), AddedMessage::CaseNotFound);
        }
    }
    let from_reporter = Message {
        author: Author::Reporter,
        kind: MessageKind::Message,
        sent_on: today,
        text: MessageText::new("Additional details").unwrap(),
    };
    let (a, b) = tokio::join!(
        store.reply(&handler, id, MessageKind::Message, text(), today),
        store.add_message(ReceiptCodeHash([1; 32]), from_reporter)
    );
    assert_eq!(a.unwrap(), AddedMessage::Added);
    assert_eq!(b.unwrap(), AddedMessage::Added);
    let view = store.read_case(&handler, id).await.unwrap().unwrap();
    assert_eq!(view.messages.len(), 2);
    let reporter = store.find(ReceiptCodeHash([1; 32])).await.unwrap().unwrap();
    assert_eq!(reporter.messages, view.messages);
    assert!(
        reporter
            .messages
            .iter()
            .any(|m| m.author == Author::CaseHandler && m.text == text() && m.sent_on == today)
    );
    sqlx::query("DELETE FROM case_assignments WHERE case_id=$1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    assert!(store.assigned(&handler).await.unwrap().readable.is_empty());
    let sent = store
        .reply(&handler, id, MessageKind::Message, text(), today)
        .await;
    assert_eq!(sent.unwrap(), AddedMessage::CaseNotFound);
    assert!(
        store
            .find(ReceiptCodeHash([2; 32]))
            .await
            .unwrap()
            .unwrap()
            .messages
            .is_empty()
    );
}

async fn assigned_case(pool: &PgPool) -> (EncryptedCaseStore, Uuid, SessionHash) {
    let store = EncryptedCaseStore::new(Database::from(pool.clone()), master_key());
    let report = Report::new("Bribes", None, None).unwrap();
    store.create(case(1, report)).await.unwrap();
    let id = stored_report(pool).await.0;
    let session = staff_session(pool, "handler", 1, id).await;
    (store, id, session)
}

#[sqlx::test]
async fn acknowledgement_and_feedback_are_seen_by_both_sides(pool: PgPool) {
    let (store, id, session) = assigned_case(&pool).await;
    for (kind, day) in [
        (MessageKind::Message, "2027-01-11"),
        (MessageKind::Acknowledgement, "2027-01-12"),
        (MessageKind::Feedback, "2027-02-01"),
        (MessageKind::Feedback, "2027-03-01"),
    ] {
        let text = MessageText::new("Hi").unwrap();
        let sent = store
            .reply(&session, id, kind, text, day.parse().unwrap())
            .await;
        assert_eq!(sent.unwrap(), AddedMessage::Added);
    }

    let view = store.read_case(&session, id).await.unwrap().unwrap();
    assert_eq!(view.dates.acknowledged, "2027-01-12".parse().ok());
    assert_eq!(view.dates.feedback, "2027-02-01".parse().ok());
    let assigned = store.assigned(&session).await.unwrap();
    assert_eq!(assigned.readable, [(id, view.dates)]);
    let reporter = store.find(ReceiptCodeHash([1; 32])).await.unwrap().unwrap();
    assert_eq!(reporter.messages, view.messages);
}

#[sqlx::test]
async fn simultaneous_acknowledgements_leave_one(pool: PgPool) {
    let (store, id, session) = assigned_case(&pool).await;
    let acknowledge = || {
        let (store, session) = (store.clone(), SessionHash(session.0));
        tokio::spawn(async move {
            let text = MessageText::new("We have received your report").unwrap();
            let today = "2027-01-12".parse().unwrap();
            store
                .reply(&session, id, MessageKind::Acknowledgement, text, today)
                .await
        })
    };
    let sending: Vec<_> = (0..5).map(|_| acknowledge()).collect();
    let mut added = 0;
    for task in sending {
        match task.await.unwrap().unwrap() {
            AddedMessage::Added => added += 1,
            other => assert_eq!(other, AddedMessage::AlreadyAcknowledged),
        }
    }
    assert_eq!(added, 1);
    let view = store.read_case(&session, id).await.unwrap().unwrap();
    assert_eq!(view.messages.len(), 1);

    // The database refuses a second one by itself, and one from the reporter.
    for (number, author) in [(8, "case_handler"), (9, "reporter")] {
        let stored = sqlx::query(
            "INSERT INTO messages (case_id, number, author, kind, sent_on, body)
             VALUES ($1, $2, $3, 'acknowledgement', '2027-01-12', '')",
        )
        .bind(id)
        .bind(number)
        .bind(author)
        .execute(&pool)
        .await;
        assert!(stored.is_err(), "{author}");
    }
}

#[sqlx::test]
async fn a_changed_kind_or_date_is_damage_and_not_a_false_status(pool: PgPool) {
    let (store, id, session) = assigned_case(&pool).await;
    for kind in [MessageKind::Message, MessageKind::Feedback] {
        let text = MessageText::new("Hi").unwrap();
        let today = "2027-01-12".parse().unwrap();
        store.reply(&session, id, kind, text, today).await.unwrap();
    }
    for (change, undo) in [
        (
            "UPDATE messages SET kind = 'acknowledgement' WHERE number = 1",
            "UPDATE messages SET kind = 'message' WHERE number = 1",
        ),
        (
            "UPDATE messages SET sent_on = 'infinity' WHERE number = 2",
            "UPDATE messages SET sent_on = '2027-01-12' WHERE number = 2",
        ),
        (
            "UPDATE messages SET sent_on = sent_on - 1 WHERE number = 2",
            "UPDATE messages SET sent_on = sent_on + 1 WHERE number = 2",
        ),
    ] {
        sqlx::query(change).execute(&pool).await.unwrap();
        let assigned = store.assigned(&session).await.unwrap();
        assert!(assigned.readable.is_empty(), "{change}");
        assert_eq!(assigned.damaged[0].0, id, "{change}");
        sqlx::query(undo).execute(&pool).await.unwrap();
        assert_eq!(store.assigned(&session).await.unwrap().readable.len(), 1);
    }
}

/// Without the acknowledgement, the deadline for feedback would be later, and late feedback could look like it was in time.
#[sqlx::test]
async fn a_hidden_acknowledgement_is_damage_everywhere(pool: PgPool) {
    let (store, id, session) = assigned_case(&pool).await;
    for (kind, day) in [
        (MessageKind::Acknowledgement, "2027-01-10"),
        (MessageKind::Feedback, "2027-04-15"),
    ] {
        let text = MessageText::new("Hi").unwrap();
        store
            .reply(&session, id, kind, text, day.parse().unwrap())
            .await
            .unwrap();
    }
    for change in [
        "UPDATE messages SET kind = 'message' WHERE number = 1",
        "DELETE FROM messages WHERE number = 1",
    ] {
        sqlx::query(change).execute(&pool).await.unwrap();
        let assigned = store.assigned(&session).await.unwrap();
        assert!(assigned.readable.is_empty(), "{change}");
        assert_eq!(assigned.damaged[0].0, id);
        assert!(store.read_case(&session, id).await.is_err(), "{change}");
        assert!(store.find(ReceiptCodeHash([1; 32])).await.is_err());
    }
}

/// Messages from before kinds existed were stored without one.
#[sqlx::test]
async fn messages_without_a_kind_are_ordinary_messages(pool: PgPool) {
    let store = store_with_cases(&pool).await;
    let code = ReceiptCodeHash([1; 32]);
    let sent = message(Author::CaseHandler, "Hi");
    store.add_message(code, sent.clone()).await.unwrap();
    sqlx::query("UPDATE messages SET kind = DEFAULT")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(store.find(code).await.unwrap().unwrap().messages, [sent]);
}
