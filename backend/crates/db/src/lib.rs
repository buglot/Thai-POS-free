//! The database: one connection, one migration list, and the tables as SeaORM entities.
//!
//! The design, its rules R1 to R11 and the class diagram: `docs/design/db.md`.
//! This crate knows tables and columns. Who may do what stays in `pos-domain`.
//!
//! | Item            | Holds                                              | Why                                                   |
//! | --------------- | -------------------------------------------------- | ----------------------------------------------------- |
//! | `connect`       | A pool to Postgres or to a SQLite file             | Turns on the SQLite settings that Postgres has by default, such as foreign keys. |
//! | `migrate`       | Runs each migration that has not run yet           | The server calls it at start. A second call does nothing. |
//! | `lock_order`    | The order row, locked until the transaction ends   | R9. Two writes to one order run one after the other on both databases. |
//! | `TRACED_TABLES` | Every table with a `trace_id` column               | The US-021 search runs one query per table.          |
//! | `id`            | `UserId`, `OrderId` and the other row IDs           | A function that takes an `OrderId` cannot get a `UserId`. |
//! | `column`        | Each domain type to its column text and back       | The text names live in one place. Old rows hold them. |
//! | `entity`        | One module per table                               | Plain Rust values, as the database stores them.       |

pub mod column;
pub mod entity;
pub mod id;
mod migration;
#[cfg(feature = "test-util")]
pub mod test_db;

use std::time::Duration;

use chrono::{DateTime, Utc};
use sea_orm::sea_query::Expr;
use sea_orm::sqlx::sqlite::{SqliteJournalMode, SqliteSynchronous};
use sea_orm::{
    ColumnTrait, ConnectOptions, Database, DatabaseConnection, DatabaseTransaction, DbErr, EntityTrait, QueryFilter,
    SqlErr,
};
use sea_orm_migration::MigratorTrait;

use crate::entity::orders;
use crate::id::OrderId;
use crate::migration::Migrator;

/// Every table with a `trace_id` column. A test fails when a table has the column and is missing here.
pub const TRACED_TABLES: &[&str] = &["orders", "order_items", "item_moves", "audit_log"];

/// Opens a pool to `url`, such as `postgres://user:pass@host/pos` or `sqlite://pos.db?mode=rwc`.
pub async fn connect(url: &str) -> Result<DatabaseConnection, DbErr> {
    let mut options = ConnectOptions::new(url);
    options.map_sqlx_sqlite_opts(|sqlite| {
        sqlite
            .foreign_keys(true)
            // Readers do not wait for a writer.
            .journal_mode(SqliteJournalMode::Wal)
            // A second writer waits for the first instead of failing.
            .busy_timeout(Duration::from_secs(5))
            // A committed payment survives a power cut.
            .synchronous(SqliteSynchronous::Full)
    });
    Database::connect(options).await
}

/// Runs each migration that has not run yet, each in its own transaction.
pub async fn migrate(db: &DatabaseConnection) -> Result<(), DbErr> {
    Migrator::up(db, None).await
}

/// Whether `err` is a unique index refusing a second row, such as a repeated `client_id`.
pub fn is_unique_violation(err: &DbErr) -> bool {
    matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_)))
}

/// R9. Writes `updated_at_ms` on the order, which locks it until `tx` ends, and returns the row.
/// Returns `DbErr::RecordNotFound` when no order has this ID.
pub async fn lock_order(tx: &DatabaseTransaction, id: OrderId, now: DateTime<Utc>) -> Result<orders::Model, DbErr> {
    let updated = orders::Entity::update_many()
        .col_expr(orders::Column::UpdatedAtMs, Expr::value(column::time_ms(now)))
        .filter(orders::Column::Id.eq(id.0))
        .exec(tx)
        .await?;
    if updated.rows_affected == 0 {
        return Err(DbErr::RecordNotFound(format!("order {}", id.0)));
    }

    let order = orders::Entity::find_by_id(id.0).one(tx).await?;
    match order {
        Some(order) => Ok(order),
        None => Err(DbErr::RecordNotFound(format!("order {}", id.0))),
    }
}
