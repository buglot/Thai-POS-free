//! Business rules with no I/O. Nothing here knows about HTTP or SQL.
//!
//! Class diagram of every public type: `docs/design/domain.md`.

mod bill;
mod money;
mod promptpay;
mod role;

pub use bill::{Bill, BillLine, Rate, VatMode};
pub use money::Satang;
pub use promptpay::{PromptPayAmountError, PromptPayId, PromptPayIdError, PromptPayKind};
pub use role::{Permission, Role};
