//! A fresh, migrated database of each kind, for tests. Behind the feature `test-util`.
//!
//! | Kind     | Where it comes from                                                  | When                          |
//! | -------- | -------------------------------------------------------------------- | ----------------------------- |
//! | SQLite   | A new file in a temporary folder                                     | Always                        |
//! | Postgres | `CREATE DATABASE pos_test_<random>` on the server in `POS_TEST_POSTGRES_URL` | When the variable is set |
//!
//! When `CI` is set and `POS_TEST_POSTGRES_URL` is not, the helper panics, so CI never skips Postgres without a sign.
//! The URL ends in a database name that exists, such as `postgres://postgres:postgres@localhost:5432/postgres`.

use std::fmt;

use sea_orm::{ConnectionTrait, DatabaseConnection};
use tempfile::TempDir;

/// Which database a test runs on. A failure message names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbKind {
    Sqlite,
    Postgres,
}

impl fmt::Display for DbKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DbKind::Sqlite => f.write_str("SQLite"),
            DbKind::Postgres => f.write_str("Postgres"),
        }
    }
}

/// One migrated database. The SQLite folder is removed when this value is dropped.
pub struct TestDb {
    pub kind: DbKind,
    pub db: DatabaseConnection,
    _folder: Option<TempDir>,
}

/// A fresh, migrated SQLite database, and a Postgres one when `POS_TEST_POSTGRES_URL` is set.
pub async fn test_databases() -> Vec<TestDb> {
    let mut databases = vec![sqlite().await];
    match std::env::var("POS_TEST_POSTGRES_URL") {
        Ok(server) => databases.push(postgres(&server).await),
        Err(_) => {
            if std::env::var_os("CI").is_some() {
                panic!("CI is set, so POS_TEST_POSTGRES_URL must be set too");
            }
        }
    }
    databases
}

async fn sqlite() -> TestDb {
    let folder = TempDir::new().expect("a temporary folder");
    // A URL path uses `/`, also on Windows, such as `sqlite:///C:/Temp/x/pos.db`.
    let path = folder.path().join("pos.db").display().to_string().replace('\\', "/");
    let url = format!("sqlite:///{}?mode=rwc", path.trim_start_matches('/'));
    let db = migrated(&url).await;
    TestDb { kind: DbKind::Sqlite, db, _folder: Some(folder) }
}

async fn postgres(server: &str) -> TestDb {
    let name = format!("pos_test_{}", uuid::Uuid::new_v4().simple());
    let admin = crate::connect(server).await.expect("POS_TEST_POSTGRES_URL connects");
    admin.execute_unprepared(&format!("CREATE DATABASE {name}")).await.expect("CREATE DATABASE");
    admin.close().await.expect("close the admin pool");

    let Some(slash) = server.rfind('/') else {
        panic!("POS_TEST_POSTGRES_URL ends in /<database>: {server}");
    };
    let url = format!("{}/{name}", &server[..slash]);
    let db = migrated(&url).await;
    TestDb { kind: DbKind::Postgres, db, _folder: None }
}

async fn migrated(url: &str) -> DatabaseConnection {
    let db = crate::connect(url).await.expect("connect");
    crate::migrate(&db).await.expect("migrate");
    db
}
