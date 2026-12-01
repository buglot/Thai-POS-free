//! When to stop.
//!
//! `signal` ends when the server should stop. `axum::serve` then takes no new requests,
//! lets the open ones finish, and returns.
//!
//! | Signal  | Who sends it                                   |
//! | ------- | ---------------------------------------------- |
//! | Ctrl+C  | A person in the terminal. Windows and Unix.     |
//! | SIGTERM | `docker stop` and `docker compose down`. Unix only. |
//!
//! Without the SIGTERM handler Docker waits 10 seconds, then kills the server in the middle of a request.
//!
//! If the program cannot listen for a signal, it logs an error and waits for the other signal.
//! It does not stop the server.

/// Ends on the first of Ctrl+C or SIGTERM.
pub async fn signal() {
    tokio::select! {
        () = ctrl_c() => tracing::info!("Ctrl+C, shutting down"),
        () = terminate() => tracing::info!("SIGTERM, shutting down"),
    }
}

async fn ctrl_c() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => {}
        Err(error) => {
            tracing::error!(%error, "cannot listen for Ctrl+C");
            std::future::pending::<()>().await;
        }
    }
}

#[cfg(unix)]
async fn terminate() {
    use tokio::signal::unix::{SignalKind, signal};

    match signal(SignalKind::terminate()) {
        Ok(mut sigterm) => {
            sigterm.recv().await;
        }
        Err(error) => {
            tracing::error!(%error, "cannot listen for SIGTERM");
            std::future::pending::<()>().await;
        }
    }
}

/// Windows has no SIGTERM. This never ends.
#[cfg(not(unix))]
async fn terminate() {
    std::future::pending::<()>().await;
}
