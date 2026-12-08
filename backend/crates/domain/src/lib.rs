//! Business rules with no I/O. Nothing here knows about HTTP or SQL.
//!
//! Class diagram of every public type: `docs/design/domain.md`.

mod bill;
mod money;
mod order;
mod promptpay;
mod role;
mod trace_id;

pub use bill::{Bill, BillLine, Rate, VatMode};
pub use money::Satang;
pub use order::{AllowedMove, ItemStatus, OrderStatus, RefusedMove};
pub use promptpay::{PromptPayAmountError, PromptPayId, PromptPayIdError, PromptPayKind};
pub use role::{Permission, Role};
pub use trace_id::TraceId;
