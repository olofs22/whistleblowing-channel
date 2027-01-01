use std::{env, error::Error, sync::Arc};

use api::{
    ApiDoc,
    config::{Config, database_url},
    logging, router,
};
use application::{follow_up::FollowUp, submit_report::SubmitReport};
use infrastructure::{
    case_store::EncryptedCaseStore, clock::SystemClock, database::Database, encryption::MasterKey,
    receipt_codes::HmacReceiptCodes,
};
use tokio::{net::TcpListener, signal};
use tracing_subscriber::{EnvFilter, util::SubscriberInitExt};
use utoipa::OpenApi;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // `api openapi` prints the specification that the frontend client is generated from.
    let command = env::args().nth(1);
    if command.as_deref() == Some("openapi") {
        println!("{}", ApiDoc::openapi().to_pretty_json()?);
        return Ok(());
    }

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    logging::subscriber(filter, std::io::stdout).init();

    // `api migrate` updates the database schema and exits.
    match command.as_deref() {
        None => {}
        Some("migrate") => {
            Database::connect_lazy(&database_url()?)?.migrate().await?;
            tracing::info!("the database is up to date");
            return Ok(());
        }
        Some(_) => return Err("unknown command, expected none, `migrate` or `openapi`".into()),
    }

    let config = Config::from_env()?;
    let database = Database::connect_lazy(&config.database_url)?;
    let cases = EncryptedCaseStore::new(database.clone(), MasterKey::new(config.master_key));
    let codes = HmacReceiptCodes::new(config.receipt_code_key);
    let submit_report = SubmitReport::new(cases.clone(), codes.clone(), SystemClock);
    let follow_up = FollowUp::new(cases.clone(), codes, SystemClock);
    let origin = match env::var("STAFF_ORIGIN") {
        Ok(origin) => origin,
        Err(env::VarError::NotPresent) => "http://localhost:8080".to_owned(),
        Err(error) => return Err(error.into()),
    };
    let auth = infrastructure::passkeys::Passkeys::new(database.clone(), origin)?;
    let app = router(
        Arc::new(database),
        Arc::new(submit_report),
        Arc::new(follow_up),
    )
    .merge(api::staff::routes(auth, cases));
    let listener = TcpListener::bind(config.bind_address).await?;
    tracing::info!(address = %listener.local_addr()?, "listening");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        if let Err(error) = signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for Ctrl+C");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}
