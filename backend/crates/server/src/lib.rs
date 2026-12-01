//! The Thai POS server. Today it answers one route, `GET /healthz`.
//!
//! Class diagram, and the path from start to shutdown: `docs/design/server.md`.
//!
//! `main.rs` reads the settings and starts the server. The parts live in this library,
//! so that tests can call them without starting a process.
//!
//! | Module     | What it does                                                        |
//! | ---------- | ------------------------------------------------------------------- |
//! | `config`   | Reads `POS_BIND`, the address the server listens on                 |
//! | `health`   | The `/healthz` route, and the `healthcheck` command that calls it   |
//! | `shutdown` | Waits for Ctrl+C, or SIGTERM from `docker stop`                     |
//!
//! Types in this file:
//!
//! | Type     | Why                                                                         |
//! | -------- | --------------------------------------------------------------------------- |
//! | `Router` | axum's table of routes. `app` builds it. `main.rs` serves it, tests call it. |

pub mod config;
pub mod health;
pub mod shutdown;

use axum::Router;
use axum::middleware::from_fn;
use axum::routing::get;
use pos_kernel::trace;

/// Every route of the server.
///
/// The trace middleware is added last, so it wraps every route.
/// Every answer, a 404 too, has an `x-trace-id` header.
pub fn app() -> Router {
    Router::new().route(health::PATH, get(health::healthz)).layer(from_fn(trace::middleware))
}
