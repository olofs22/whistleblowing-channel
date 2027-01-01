use tracing::Subscriber;
use tracing_subscriber::{EnvFilter, filter::filter_fn, fmt::MakeWriter, layer::SubscriberExt};

/// The WebAuthn library logs parts of the request when it cannot read them. It is silent whatever `filter` says,
/// because a more specific directive in `RUST_LOG` would win over one that turns it off.
pub fn subscriber<W>(filter: EnvFilter, writer: W) -> impl Subscriber + Send + Sync
where
    W: for<'w> MakeWriter<'w> + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(writer)
        .finish()
        .with(filter_fn(|metadata| {
            !metadata.target().starts_with("webauthn_rs_core")
        }))
}

/// Runs `action` and returns what it logged.
#[cfg(test)]
pub(crate) fn capture(base: &str, action: impl FnOnce()) -> String {
    use std::{
        io::{self, Write},
        sync::{Arc, Mutex},
    };

    #[derive(Clone, Default)]
    struct Buffer(Arc<Mutex<Vec<u8>>>);

    impl Write for Buffer {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    let buffer = Buffer::default();
    let writer = buffer.clone();
    let subscriber = subscriber(EnvFilter::new(base), move || writer.clone());
    tracing::subscriber::with_default(subscriber, action);
    let bytes = buffer.0.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_webauthn_library_never_logs_request_data() {
        for base in ["info", "trace", "info,webauthn_rs_core::internals=error"] {
            let logs = capture(base, || {
                tracing::error!(target: "webauthn_rs_core::internals", "request bytes");
                tracing::error!("our own error");
            });
            assert!(!logs.contains("request bytes"));
            assert!(logs.contains("our own error"));
        }
    }
}
