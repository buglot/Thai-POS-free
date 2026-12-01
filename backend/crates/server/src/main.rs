//! Starts the Thai POS server.
//!
//! | Command                   | What it does                                                    |
//! | ------------------------- | --------------------------------------------------------------- |
//! | `pos-server`              | Listens on `POS_BIND` until Ctrl+C or SIGTERM                   |
//! | `pos-server healthcheck`  | Calls `/healthz` of the server on `POS_BIND`. Exit code 0 or 1. |
//!
//! Both read the same `POS_BIND`, so the health check finds the server without its own setting.
//! A wrong `POS_BIND` stops the program with exit code 1 and a message that says what to set.
//!
//! Types in this file:
//!
//! | Type          | Why                                                                     |
//! | ------------- | ----------------------------------------------------------------------- |
//! | `SocketAddr`  | The address from `POS_BIND`                                             |
//! | `TcpListener` | The open port. `axum::serve` takes requests from it.                    |
//! | `EnvFilter`   | Keeps the log lines that `RUST_LOG` asks for                            |
//! | `ExitCode`    | 0 for success, 1 for failure. Docker reads it from `healthcheck`.       |

use std::env;
use std::net::SocketAddr;
use std::process::ExitCode;

use pos_server::{config, health, shutdown};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    start_log();

    let bind = match config::bind_address(env::var(config::BIND_VARIABLE)) {
        Ok(address) => address,
        Err(message) => {
            tracing::error!("{message}");
            return ExitCode::FAILURE;
        }
    };

    let command = env::args().nth(1);
    match command.as_deref() {
        None => serve(bind).await,
        Some("healthcheck") => healthcheck(bind).await,
        Some(other) => {
            tracing::error!("unknown command {other:?}. Run with no command to serve, or with `healthcheck`.");
            ExitCode::FAILURE
        }
    }
}

/// Writes log lines to stdout. `RUST_LOG` picks the lines. Without it, or when it is wrong, `info`.
fn start_log() {
    let filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => EnvFilter::new("info"),
    };
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

async fn serve(bind: SocketAddr) -> ExitCode {
    let listener = match TcpListener::bind(bind).await {
        Ok(listener) => listener,
        Err(error) => {
            tracing::error!(%error, "cannot listen on {bind}");
            return ExitCode::FAILURE;
        }
    };
    tracing::info!("listening on {bind}");

    let server = axum::serve(listener, pos_server::app()).with_graceful_shutdown(shutdown::signal());
    match server.await {
        Ok(()) => {
            tracing::info!("stopped");
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!(%error, "the server failed");
            ExitCode::FAILURE
        }
    }
}

async fn healthcheck(bind: SocketAddr) -> ExitCode {
    match health::check(health::probe_address(bind)).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            tracing::error!("{message}");
            ExitCode::FAILURE
        }
    }
}
