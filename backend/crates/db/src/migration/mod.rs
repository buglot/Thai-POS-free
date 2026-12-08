//! The list of migrations, oldest first. A merged migration never changes. A fix is a new migration.
//! How to add one: `docs/design/db.md`, section 7.

mod m20261208_000001_t08_core;

use sea_orm_migration::{MigrationTrait, MigratorTrait};

pub struct Migrator;

impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20261208_000001_t08_core::Migration)]
    }
}
