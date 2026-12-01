//! Business rules with no I/O. Nothing here knows about HTTP or SQL.
//!
//! Class diagram of every public type: `docs/design/domain.md`.

mod bill;
mod money;

pub use bill::{Bill, BillLine, Rate, VatMode};
pub use money::Satang;
