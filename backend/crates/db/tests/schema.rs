//! The T-08 tests of `docs/design/db.md`, section 7.
//!
//! Each test runs on every database that `test_databases()` gives, and names the database in its failure message.
//! OK cases check that a row the code writes is kept as written. NG cases check that the database refuses a bad row.

use std::time::Duration;

use chrono::{DateTime, Utc};
use pos_db::column;
use pos_db::entity::{audit_log, dining_tables, item_moves, menu_items, order_items, orders, users};
use pos_db::id::OrderId;
use pos_db::test_db::{TestDb, test_databases};
use pos_db::{TRACED_TABLES, is_unique_violation, lock_order, migrate};
use pos_domain::{AllowedMove, ItemStatus, OrderStatus, Permission, Role, Satang, TraceId};
use sea_orm::sea_query::{Alias, Asterisk, Expr, ExprTrait, Query};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, Set, Statement, TransactionTrait,
};

/// The request that writes most rows.
const TRACE: &str = "4bf92f3577b34da6a3ce929d0e0e4736";
/// Another request, so a search by `TRACE` must leave its rows out.
const OTHER_TRACE: &str = "0af7651916cd43dd8448eb211c80319c";
/// 8 December 2026, 12:00:00.123 in UTC.
const NOON_MS: i64 = 1_796_731_200_123;

async fn add_user(db: &DatabaseConnection, username: &str, role: Role) -> Result<users::Model, DbErr> {
    users::ActiveModel {
        username: Set(username.to_owned()),
        display_name: Set(username.to_owned()),
        role: Set(column::role_text(role).to_owned()),
        password_hash: Set("$argon2id$v=19$m=19456,t=2,p=1$c2FsdA$aGFzaA".to_owned()),
        created_at_ms: Set(NOON_MS),
        removed_at_ms: Set(None),
        ..Default::default()
    }
    .insert(db)
    .await
}

async fn add_menu_item(db: &DatabaseConnection, price: Satang) -> Result<menu_items::Model, DbErr> {
    menu_items::ActiveModel {
        name_th: Set("ผัดกะเพรา".to_owned()),
        name_en: Set("Basil stir-fry".to_owned()),
        price_satang: Set(price.0),
        sold_out: Set(false),
        sort_order: Set(1),
        created_at_ms: Set(NOON_MS),
        removed_at_ms: Set(None),
        ..Default::default()
    }
    .insert(db)
    .await
}

async fn add_table(db: &DatabaseConnection, name: &str) -> Result<dining_tables::Model, DbErr> {
    dining_tables::ActiveModel {
        name: Set(name.to_owned()),
        link_token: Set(format!("token-{name}")),
        sort_order: Set(1),
        created_at_ms: Set(NOON_MS),
        removed_at_ms: Set(None),
        ..Default::default()
    }
    .insert(db)
    .await
}

/// An order on `table_id`, or a takeaway order when it is `None`.
async fn add_order(
    db: &DatabaseConnection,
    table_id: Option<i64>,
    status: OrderStatus,
    trace: &str,
) -> Result<orders::Model, DbErr> {
    let closed_at_ms = match status {
        OrderStatus::Open => None,
        OrderStatus::Paid | OrderStatus::Cancelled => Some(NOON_MS),
    };
    orders::ActiveModel {
        table_id: Set(table_id),
        status: Set(column::order_status_text(status).to_owned()),
        opened_by: Set(None),
        opened_at_ms: Set(NOON_MS),
        updated_at_ms: Set(NOON_MS),
        closed_at_ms: Set(closed_at_ms),
        trace_id: Set(trace.to_owned()),
        ..Default::default()
    }
    .insert(db)
    .await
}

/// A line with the status text `status`, so a test can also write a name the code never writes.
async fn add_item<C: ConnectionTrait>(
    db: &C,
    order_id: i64,
    menu_item_id: i64,
    status: &str,
    client_id: &str,
    trace: &str,
) -> Result<order_items::Model, DbErr> {
    order_items::ActiveModel {
        order_id: Set(order_id),
        menu_item_id: Set(menu_item_id),
        name_th: Set("ผัดกะเพรา".to_owned()),
        name_en: Set("Basil stir-fry".to_owned()),
        unit_price_satang: Set(6_000),
        qty: Set(1),
        note: Set(None),
        status: Set(status.to_owned()),
        client_id: Set(client_id.to_owned()),
        added_by: Set(None),
        added_at_ms: Set(NOON_MS),
        trace_id: Set(trace.to_owned()),
        ..Default::default()
    }
    .insert(db)
    .await
}

/// A move as `check_move` returns it. Built by hand, so a test can also save a move the rules refuse.
fn step(from: ItemStatus, to: ItemStatus, permission: Permission, trace: &str) -> AllowedMove {
    let trace_id = TraceId::parse(trace).unwrap_or_else(|| panic!("a valid trace ID: {trace}"));
    AllowedMove { from, to, permission, trace_id }
}

async fn add_move(
    db: &DatabaseConnection,
    item_id: i64,
    moved_by: i64,
    step: &AllowedMove,
    remark: Option<&str>,
) -> Result<item_moves::Model, DbErr> {
    item_moves::ActiveModel {
        item_id: Set(item_id),
        from_status: Set(column::item_status_text(step.from).to_owned()),
        to_status: Set(column::item_status_text(step.to).to_owned()),
        permission: Set(column::permission_text(step.permission).to_owned()),
        moved_by: Set(moved_by),
        remark: Set(remark.map(str::to_owned)),
        moved_at_ms: Set(NOON_MS),
        trace_id: Set(step.trace_id.to_string()),
        ..Default::default()
    }
    .insert(db)
    .await
}

async fn add_audit(db: &DatabaseConnection, user_id: i64, trace: &str) -> Result<audit_log::Model, DbErr> {
    audit_log::ActiveModel {
        at_ms: Set(NOON_MS),
        user_id: Set(Some(user_id)),
        action: Set("user_created".to_owned()),
        target: Set(Some(format!("users:{user_id}"))),
        detail: Set(None),
        trace_id: Set(trace.to_owned()),
        ..Default::default()
    }
    .insert(db)
    .await
}

/// A user, a dish and an open order on table A1, the rows most tests start from.
struct Shop {
    user: users::Model,
    dish: menu_items::Model,
    table: dining_tables::Model,
    order: orders::Model,
}

async fn shop(test: &TestDb) -> Shop {
    let kind = test.kind;
    let user = add_user(&test.db, "somchai", Role::Manager).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
    let dish = add_menu_item(&test.db, Satang(6_000)).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
    let table = add_table(&test.db, "A1").await.unwrap_or_else(|e| panic!("{kind}: {e}"));
    let order =
        add_order(&test.db, Some(table.id), OrderStatus::Open, TRACE).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
    Shop { user, dish, table, order }
}

/// OK: a second start runs no migration and keeps the rows.
#[tokio::test]
async fn ok_migrate_twice_changes_nothing() {
    for test in test_databases().await {
        let kind = test.kind;
        add_user(&test.db, "somchai", Role::Admin).await.unwrap_or_else(|e| panic!("{kind}: {e}"));

        migrate(&test.db).await.unwrap_or_else(|e| panic!("{kind}: the second migrate failed: {e}"));

        let sql = Statement::from_string(test.db.get_database_backend(), "SELECT count(*) AS n FROM seaql_migrations");
        let row = test.db.query_one_raw(sql).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        let applied = row.and_then(|row| row.try_get::<i64>("", "n").ok());
        assert_eq!(applied, Some(1), "{kind}: the one T-08 migration is recorded once");
        let users = users::Entity::find().count(&test.db).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        assert_eq!(users, 1, "{kind}: the user is still there");
    }
}

/// OK: both databases make the keys, 1 then 2.
#[tokio::test]
async fn ok_ids_count_up_from_one() {
    for test in test_databases().await {
        let kind = test.kind;
        let first = add_user(&test.db, "somchai", Role::Employee).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        let second = add_user(&test.db, "malee", Role::Employee).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        assert_eq!((first.id, second.id), (1, 2), "{kind}");
    }
}

/// OK: the largest amount `Satang` holds, and zero, come back unchanged. The `CHECK` refuses a negative price.
#[tokio::test]
async fn ok_money_keeps_zero_and_i64_max() {
    for test in test_databases().await {
        let kind = test.kind;
        for price in [Satang(0), Satang(i64::MAX)] {
            let saved = add_menu_item(&test.db, price).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
            let read =
                menu_items::Entity::find_by_id(saved.id).one(&test.db).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
            assert_eq!(read.map(|row| Satang(row.price_satang)), Some(price), "{kind}");
        }
        assert!(add_menu_item(&test.db, Satang(-1)).await.is_err(), "{kind}: a negative price is refused");
    }
}

/// OK: a time with milliseconds comes back equal.
#[tokio::test]
async fn ok_time_keeps_its_milliseconds() {
    for test in test_databases().await {
        let kind = test.kind;
        let noon: DateTime<Utc> = column::time(NOON_MS).unwrap_or_else(|e| panic!("{e}"));
        let shop = shop(&test).await;

        let read =
            orders::Entity::find_by_id(shop.order.id).one(&test.db).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        let opened = read.map(|row| column::time(row.opened_at_ms));
        assert_eq!(opened, Some(Ok(noon)), "{kind}");
        assert_eq!(noon.timestamp_subsec_millis(), 123, "{kind}");
    }
}

/// OK: each name of each enum is accepted by its `CHECK` and reads back as the same variant.
#[tokio::test]
async fn ok_every_enum_name_round_trips() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;

        for (n, role) in column::ALL_ROLES.into_iter().enumerate() {
            let user =
                add_user(&test.db, &format!("role{n}"), role).await.unwrap_or_else(|e| panic!("{kind} {role:?}: {e}"));
            assert_eq!(column::role(&user.role), Ok(role), "{kind}");
        }
        for status in column::ALL_ORDER_STATUSES {
            let order =
                add_order(&test.db, None, status, TRACE).await.unwrap_or_else(|e| panic!("{kind} {status:?}: {e}"));
            assert_eq!(column::order_status(&order.status), Ok(status), "{kind}");
        }
        for (n, status) in column::ALL_ITEM_STATUSES.into_iter().enumerate() {
            let text = column::item_status_text(status);
            let client_id = format!("00000000-0000-4000-8000-00000000000{n}");
            let item = add_item(&test.db, shop.order.id, shop.dish.id, text, &client_id, TRACE)
                .await
                .unwrap_or_else(|e| panic!("{kind} {status:?}: {e}"));
            assert_eq!(column::item_status(&item.status), Ok(status), "{kind}");
            assert!(column::client_id(&item.client_id).is_ok(), "{kind}");

            let moved = add_move(
                &test.db,
                item.id,
                shop.user.id,
                &step(status, status, Permission::Operate, TRACE),
                Some("test"),
            )
            .await
            .unwrap_or_else(|e| panic!("{kind} {status:?}: {e}"));
            assert_eq!(column::item_status(&moved.from_status), Ok(status), "{kind}");
            assert_eq!(column::item_status(&moved.to_status), Ok(status), "{kind}");
        }
        let item =
            order_items::Entity::find().one(&test.db).await.ok().flatten().unwrap_or_else(|| panic!("{kind}: a line"));
        for permission in column::ALL_PERMISSIONS {
            let moved = add_move(
                &test.db,
                item.id,
                shop.user.id,
                &step(ItemStatus::Queued, ItemStatus::Cooking, permission, TRACE),
                None,
            )
            .await
            .unwrap_or_else(|e| panic!("{kind} {permission:?}: {e}"));
            assert_eq!(column::permission(&moved.permission), Ok(permission), "{kind}");
            assert!(column::trace_id(&moved.trace_id).is_ok(), "{kind}");
        }
    }
}

/// NG: a status name the code never writes is refused by the `CHECK` list.
#[tokio::test]
async fn ng_unknown_status_text_is_refused() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;
        let client_id = "00000000-0000-4000-8000-000000000001";

        let refused = add_item(&test.db, shop.order.id, shop.dish.id, "done", client_id, TRACE).await;
        assert!(refused.is_err(), "{kind}: \"done\" is not an item status");
        let kept = add_item(&test.db, shop.order.id, shop.dish.id, "queued", client_id, TRACE).await;
        assert!(kept.is_ok(), "{kind}: the same line with a real status is kept: {kept:?}");
    }
}

/// NG: a second open order on one table is refused. Two open takeaway orders are fine.
#[tokio::test]
async fn ng_second_open_order_on_one_table_is_refused() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;

        let second = add_order(&test.db, Some(shop.table.id), OrderStatus::Open, TRACE).await;
        match second {
            Err(err) => assert!(is_unique_violation(&err), "{kind}: {err}"),
            Ok(_) => panic!("{kind}: a second open order on A1 was kept"),
        }

        for _ in 0..2 {
            let takeaway = add_order(&test.db, None, OrderStatus::Open, TRACE).await;
            assert!(takeaway.is_ok(), "{kind}: {takeaway:?}");
        }
    }
}

/// OK: once the order is paid, the table takes a new order.
#[tokio::test]
async fn ok_paid_order_frees_its_table() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;

        let mut paid: orders::ActiveModel = shop.order.into();
        paid.status = Set(column::order_status_text(OrderStatus::Paid).to_owned());
        paid.closed_at_ms = Set(Some(NOON_MS));
        paid.update(&test.db).await.unwrap_or_else(|e| panic!("{kind}: {e}"));

        let next = add_order(&test.db, Some(shop.table.id), OrderStatus::Open, TRACE).await;
        assert!(next.is_ok(), "{kind}: {next:?}");
    }
}

/// NG: a line sent twice with one `client_id` is refused, and `is_unique_violation` says why.
#[tokio::test]
async fn ng_same_client_id_twice_is_refused() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;
        let client_id = "00000000-0000-4000-8000-000000000001";

        add_item(&test.db, shop.order.id, shop.dish.id, "queued", client_id, TRACE)
            .await
            .unwrap_or_else(|e| panic!("{kind}: {e}"));
        match add_item(&test.db, shop.order.id, shop.dish.id, "queued", client_id, TRACE).await {
            Err(err) => assert!(is_unique_violation(&err), "{kind}: {err}"),
            Ok(_) => panic!("{kind}: the second send was kept"),
        }
        let lines = order_items::Entity::find().count(&test.db).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        assert_eq!(lines, 1, "{kind}");
    }
}

/// NG: a void with no remark, or a blank one, is refused. A void with a remark is kept.
#[tokio::test]
async fn ng_void_without_remark_is_refused() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;
        let item =
            add_item(&test.db, shop.order.id, shop.dish.id, "cooking", "00000000-0000-4000-8000-000000000001", TRACE)
                .await
                .unwrap_or_else(|e| panic!("{kind}: {e}"));
        let void_step = step(ItemStatus::Cooking, ItemStatus::Voided, Permission::VoidStartedItem, TRACE);
        let void = |remark| add_move(&test.db, item.id, shop.user.id, &void_step, remark);

        assert!(void(None).await.is_err(), "{kind}: no remark");
        assert!(void(Some("   ")).await.is_err(), "{kind}: a blank remark");
        let kept = void(Some("ลูกค้ายกเลิก")).await;
        assert!(kept.is_ok(), "{kind}: {kept:?}");
    }
}

/// NG: a line for an order that does not exist is refused, so foreign keys are on, on SQLite too.
#[tokio::test]
async fn ng_line_for_a_missing_order_is_refused() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;

        let refused =
            add_item(&test.db, 999, shop.dish.id, "queued", "00000000-0000-4000-8000-000000000001", TRACE).await;
        assert!(refused.is_err(), "{kind}: order 999 does not exist");
    }
}

/// NG: two people who are not removed cannot share a username. A removed person's name is free again.
#[tokio::test]
async fn ng_two_active_users_with_one_name_are_refused() {
    for test in test_databases().await {
        let kind = test.kind;
        let first = add_user(&test.db, "somchai", Role::Employee).await.unwrap_or_else(|e| panic!("{kind}: {e}"));

        match add_user(&test.db, "somchai", Role::Employee).await {
            Err(err) => assert!(is_unique_violation(&err), "{kind}: {err}"),
            Ok(_) => panic!("{kind}: a second somchai was kept"),
        }

        let mut removed: users::ActiveModel = first.into();
        removed.removed_at_ms = Set(Some(NOON_MS));
        removed.update(&test.db).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        let again = add_user(&test.db, "somchai", Role::Employee).await;
        assert!(again.is_ok(), "{kind}: {again:?}");
    }
}

/// OK: two writers lock one order. The second waits, then sees the line the first one added.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ok_lock_order_makes_the_second_writer_wait() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;
        let order = OrderId(shop.order.id);
        let first_at = column::time(NOON_MS + 1_000).unwrap_or_else(|e| panic!("{e}"));
        let second_at = column::time(NOON_MS + 2_000).unwrap_or_else(|e| panic!("{e}"));

        let first = test.db.begin().await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        lock_order(&first, order, first_at).await.unwrap_or_else(|e| panic!("{kind}: {e}"));

        let db = test.db.clone();
        let second = tokio::spawn(async move {
            let tx = db.begin().await?;
            let locked = lock_order(&tx, order, second_at).await?;
            let lines = order_items::Entity::find().filter(order_items::Column::OrderId.eq(order.0)).count(&tx).await?;
            tx.commit().await?;
            Ok::<_, DbErr>((locked, lines))
        });

        // Without the lock, the second writer counts the lines now, before the first one adds its line.
        tokio::time::sleep(Duration::from_millis(300)).await;
        add_item(&first, order.0, shop.dish.id, "queued", "00000000-0000-4000-8000-000000000001", TRACE)
            .await
            .unwrap_or_else(|e| panic!("{kind}: {e}"));
        first.commit().await.unwrap_or_else(|e| panic!("{kind}: {e}"));

        let (locked, lines) =
            second.await.unwrap_or_else(|e| panic!("{kind}: {e}")).unwrap_or_else(|e| panic!("{kind}: {e}"));
        assert_eq!(lines, 1, "{kind}: the second writer sees the first one's line");
        assert_eq!(locked.updated_at_ms, NOON_MS + 2_000, "{kind}");
    }
}

/// OK: one trace ID finds its row in each T-08 table that holds a trace ID, and no row of another request.
#[tokio::test]
async fn ok_trace_id_finds_each_t08_row() {
    for test in test_databases().await {
        let kind = test.kind;
        let shop = shop(&test).await;
        let other =
            add_order(&test.db, None, OrderStatus::Open, OTHER_TRACE).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        for (order, trace, n) in [(shop.order.id, TRACE, 1), (other.id, OTHER_TRACE, 2)] {
            let client_id = format!("00000000-0000-4000-8000-00000000000{n}");
            let item = add_item(&test.db, order, shop.dish.id, "cooking", &client_id, trace)
                .await
                .unwrap_or_else(|e| panic!("{kind}: {e}"));
            add_move(
                &test.db,
                item.id,
                shop.user.id,
                &step(ItemStatus::Queued, ItemStatus::Cooking, Permission::Operate, trace),
                None,
            )
            .await
            .unwrap_or_else(|e| panic!("{kind}: {e}"));
            add_audit(&test.db, shop.user.id, trace).await.unwrap_or_else(|e| panic!("{kind}: {e}"));
        }

        let trace = TraceId::parse(TRACE).unwrap_or_else(|| panic!("a valid trace ID"));
        for table in TRACED_TABLES {
            let query = Query::select()
                .expr_as(Expr::col(Asterisk).count(), Alias::new("n"))
                .from(Alias::new(*table))
                .and_where(Expr::col(Alias::new("trace_id")).eq(trace.to_string()))
                .to_owned();
            let row = test.db.query_one(&query).await.unwrap_or_else(|e| panic!("{kind} {table}: {e}"));
            let found = row.and_then(|row| row.try_get::<i64>("", "n").ok());
            assert_eq!(found, Some(1), "{kind}: {table}");
        }
    }
}

/// OK: the tables with a `trace_id` column are exactly the tables in `TRACED_TABLES`.
#[tokio::test]
async fn ok_traced_tables_lists_every_trace_column() {
    for test in test_databases().await {
        let kind = test.kind;
        let sql = match test.db.get_database_backend() {
            DbBackend::Sqlite => {
                "SELECT m.name AS name FROM sqlite_master m JOIN pragma_table_info(m.name) c \
                 WHERE m.type = 'table' AND c.name = 'trace_id' ORDER BY m.name"
            }
            _ => {
                "SELECT table_name::text AS name FROM information_schema.columns \
                 WHERE table_schema = current_schema() AND column_name = 'trace_id' ORDER BY table_name"
            }
        };
        let rows = test
            .db
            .query_all_raw(Statement::from_string(test.db.get_database_backend(), sql))
            .await
            .unwrap_or_else(|e| panic!("{kind}: {e}"));
        let mut found = Vec::new();
        for row in rows {
            found.push(row.try_get::<String>("", "name").unwrap_or_else(|e| panic!("{kind}: {e}")));
        }

        let mut listed: Vec<String> = TRACED_TABLES.iter().map(|t| t.to_string()).collect();
        listed.sort();
        assert_eq!(found, listed, "{kind}");
    }
}
