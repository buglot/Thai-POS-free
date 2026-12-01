//! Parts that every service shares. Today: the trace ID and the error format.
//!
//! Class diagram and the path of one request: `docs/design/kernel.md`.

pub mod error;
pub mod trace;
