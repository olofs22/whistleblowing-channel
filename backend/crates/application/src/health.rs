use std::future::Future;

/// Reports whether the services the application depends on can be reached.
pub trait ReadinessProbe: Send + Sync {
    fn is_ready(&self) -> impl Future<Output = bool> + Send;
}
