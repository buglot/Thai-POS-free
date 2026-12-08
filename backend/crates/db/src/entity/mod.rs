//! One module per table. Each field holds the value as the database stores it, such as `status: String`.
//! A service function turns a field into its domain type with `crate::column`, right after the query.

pub mod audit_log;
pub mod dining_tables;
pub mod item_moves;
pub mod menu_items;
pub mod order_items;
pub mod orders;
pub mod users;
