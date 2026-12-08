//! Each domain type to the value its column stores, and back.
//!
//! A service function reads a row, then calls a reader here right after the query.
//! A reader returns `BadRow` for a value the code never writes. The handler turns it into an `internal` error.
//!
//! | Domain type     | Column                                                        | Read with      | Written with        |
//! | --------------- | ------------------------------------------------------------- | -------------- | ------------------- |
//! | `Role`          | `users.role`                                                  | `role`         | `role_text`         |
//! | `OrderStatus`   | `orders.status`                                               | `order_status` | `order_status_text` |
//! | `ItemStatus`    | `order_items.status`, `item_moves.from_status`, `to_status`   | `item_status`  | `item_status_text`  |
//! | `Permission`    | `item_moves.permission`                                       | `permission`   | `permission_text`   |
//! | `TraceId`       | every `trace_id`                                              | `trace_id`     | `to_string()`       |
//! | `Uuid`          | every `client_id`                                             | `client_id`    | `to_string()`       |
//! | `DateTime<Utc>` | every `_at_ms`, R6                                            | `time`         | `time_ms`           |
//!
//! The text names never change, because old rows hold them. The `CHECK` lists in the migration hold the same names.
//! A new variant goes into its `ALL_` list and its `_text` match. The compiler points at the match.

use std::fmt;

use chrono::{DateTime, Utc};
use pos_domain::{ItemStatus, OrderStatus, Permission, Role, TraceId};
use uuid::Uuid;

/// A column value that the code never writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadRow {
    /// The kind of value, such as `"role"`.
    pub what: &'static str,
    /// The value as the database holds it.
    pub text: String,
}

impl fmt::Display for BadRow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the database holds a {} the code never writes: {:?}", self.what, self.text)
    }
}

impl std::error::Error for BadRow {}

pub const ALL_ROLES: [Role; 3] = [Role::Employee, Role::Manager, Role::Admin];

pub const ALL_ORDER_STATUSES: [OrderStatus; 3] = [OrderStatus::Open, OrderStatus::Paid, OrderStatus::Cancelled];

pub const ALL_ITEM_STATUSES: [ItemStatus; 6] = [
    ItemStatus::Requested,
    ItemStatus::Queued,
    ItemStatus::Cooking,
    ItemStatus::Ready,
    ItemStatus::Served,
    ItemStatus::Voided,
];

pub const ALL_PERMISSIONS: [Permission; 10] = [
    Permission::Operate,
    Permission::VoidStartedItem,
    Permission::ApplyDiscount,
    Permission::Refund,
    Permission::ManageMenu,
    Permission::ManageTables,
    Permission::ViewReports,
    Permission::ManageUsers,
    Permission::ManageSettings,
    Permission::ViewAudit,
];

pub fn role_text(role: Role) -> &'static str {
    match role {
        Role::Employee => "employee",
        Role::Manager => "manager",
        Role::Admin => "admin",
    }
}

pub fn order_status_text(status: OrderStatus) -> &'static str {
    match status {
        OrderStatus::Open => "open",
        OrderStatus::Paid => "paid",
        OrderStatus::Cancelled => "cancelled",
    }
}

pub fn item_status_text(status: ItemStatus) -> &'static str {
    match status {
        ItemStatus::Requested => "requested",
        ItemStatus::Queued => "queued",
        ItemStatus::Cooking => "cooking",
        ItemStatus::Ready => "ready",
        ItemStatus::Served => "served",
        ItemStatus::Voided => "voided",
    }
}

pub fn permission_text(permission: Permission) -> &'static str {
    match permission {
        Permission::Operate => "operate",
        Permission::VoidStartedItem => "void_started_item",
        Permission::ApplyDiscount => "apply_discount",
        Permission::Refund => "refund",
        Permission::ManageMenu => "manage_menu",
        Permission::ManageTables => "manage_tables",
        Permission::ViewReports => "view_reports",
        Permission::ManageUsers => "manage_users",
        Permission::ManageSettings => "manage_settings",
        Permission::ViewAudit => "view_audit",
    }
}

pub fn role(text: &str) -> Result<Role, BadRow> {
    find("role", text, &ALL_ROLES, role_text)
}

pub fn order_status(text: &str) -> Result<OrderStatus, BadRow> {
    find("order status", text, &ALL_ORDER_STATUSES, order_status_text)
}

pub fn item_status(text: &str) -> Result<ItemStatus, BadRow> {
    find("item status", text, &ALL_ITEM_STATUSES, item_status_text)
}

pub fn permission(text: &str) -> Result<Permission, BadRow> {
    find("permission", text, &ALL_PERMISSIONS, permission_text)
}

pub fn trace_id(text: &str) -> Result<TraceId, BadRow> {
    match TraceId::parse(text) {
        Some(id) => Ok(id),
        None => Err(bad("trace ID", text)),
    }
}

pub fn client_id(text: &str) -> Result<Uuid, BadRow> {
    match Uuid::parse_str(text) {
        Ok(id) => Ok(id),
        Err(_) => Err(bad("client ID", text)),
    }
}

pub fn time(ms: i64) -> Result<DateTime<Utc>, BadRow> {
    match DateTime::from_timestamp_millis(ms) {
        Some(time) => Ok(time),
        None => Err(bad("time", &ms.to_string())),
    }
}

pub fn time_ms(time: DateTime<Utc>) -> i64 {
    time.timestamp_millis()
}

/// The variant in `all` whose name is `text`.
fn find<T: Copy>(what: &'static str, text: &str, all: &[T], name: fn(T) -> &'static str) -> Result<T, BadRow> {
    for &value in all {
        if name(value) == text {
            return Ok(value);
        }
    }
    Err(bad(what, text))
}

fn bad(what: &'static str, text: &str) -> BadRow {
    BadRow { what, text: text.to_owned() }
}

/// OK cases check that each value comes back. NG cases check that a value the code never writes is refused.
#[cfg(test)]
mod tests {
    use super::*;

    /// OK: each name reads back as the variant that wrote it.
    #[test]
    fn ok_each_name_reads_back() {
        for value in ALL_ROLES {
            assert_eq!(role(role_text(value)), Ok(value));
        }
        for value in ALL_ORDER_STATUSES {
            assert_eq!(order_status(order_status_text(value)), Ok(value));
        }
        for value in ALL_ITEM_STATUSES {
            assert_eq!(item_status(item_status_text(value)), Ok(value));
        }
        for value in ALL_PERMISSIONS {
            assert_eq!(permission(permission_text(value)), Ok(value));
        }
    }

    /// NG: a name in the wrong case, or a name of another column, is refused with what it is.
    #[test]
    fn ng_unknown_name_is_refused() {
        assert_eq!(role("Admin"), Err(BadRow { what: "role", text: "Admin".to_owned() }));
        assert_eq!(order_status("voided"), Err(BadRow { what: "order status", text: "voided".to_owned() }));
        assert_eq!(item_status("open"), Err(BadRow { what: "item status", text: "open".to_owned() }));
        assert_eq!(permission("admin"), Err(BadRow { what: "permission", text: "admin".to_owned() }));
    }

    /// NG: a time past what `DateTime` holds is refused, not wrapped around.
    #[test]
    fn ng_time_out_of_range_is_refused() {
        assert!(time(i64::MAX).is_err());
    }
}
