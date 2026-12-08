//! The ID of a row, one type for each table that other rows point to.
//!
//! | Type         | The `id` of     |
//! | ------------ | --------------- |
//! | `UserId`     | `users`         |
//! | `MenuItemId` | `menu_items`    |
//! | `TableId`    | `dining_tables` |
//! | `OrderId`    | `orders`        |
//! | `ItemId`     | `order_items`   |
//!
//! The database makes each ID (R3). Write one with `.0` and read one with `OrderId(value)`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MenuItemId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TableId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OrderId(pub i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ItemId(pub i64);
