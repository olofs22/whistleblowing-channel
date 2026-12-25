//! Needs a PostgreSQL server in `DATABASE_URL`. Every test gets its own database.

// Clippy only recognizes test functions, not the helpers around them.
#![allow(clippy::unwrap_used)]

use application::submit_report::{CaseStore, NewCase, ReceiptCodeHash};
use domain::report::Report;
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
        .open_case_key(id, ReceiptCodeHash([1; 32]), &key)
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
