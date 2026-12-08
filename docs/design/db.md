# Database design

Status: agreed by the owner on 2026-12-08. The T-08 code is the crate `pos-db` in `backend/crates/db`.
Two designs were written side by side and judged. This page is design A, with the best parts of design B added. See [How this page was made](#how-this-page-was-made).

This page designs every table that phase 1 needs, US-001 to US-022.
The T-08 migration creates 7 tables. Each later story creates its own tables in its own migration, with the shape on this page.
A story may still change the shape of a table it creates, in its own pull request, before that table exists.

Decided before this page: Postgres in production, SQLite for tests and a one-computer shop, SeaORM, and one database for all service crates.
See [architecture.md](../architecture.md).

## Rules every table follows

Each rule is explained here once. The tables below name the rule, such as R1.

| # | Rule | Why |
| --- | --- | --- |
| R1 | Money is `bigint` in satang (สตางค์). The column name ends in `_satang`. | It is `Satang(i64)` with no conversion. SQLite has no exact decimal type. |
| R2 | A rate is `integer` in basis points, 0 to 10,000. The column name ends in `_bp`. | It is `Rate`. 700 is 7%. |
| R3 | A primary key is `bigint`, made by the database. | A person can say "order 1042" on the phone to support. |
| R4 | A column that holds a domain `enum` is `text` with a `CHECK` list of its values. | SQLite has no enum type. Text reads well in a SQL console. |
| R5 | No column has a database default. Rust writes every value, the time too. | `now()` on Postgres and `CURRENT_TIMESTAMP` on SQLite write different values. With the time as a parameter, a test can fix the clock, such as for the 15-minute lock of US-001. |
| R6 | A time is `bigint` milliseconds since 1970, in UTC. The column name ends in `_at_ms`. | SQLite has no time type and stores a `timestamptz` as text. A number sorts and compares the same on both. Rust turns a Thai date into a range of milliseconds, so neither database needs time zone functions. |
| R7 | A history table holds the request's `trace_id` on each row. A change to any other table writes one `audit_log` row in the same transaction. | US-021 finds every row of one request. The history tables are `orders`, `order_items`, `item_moves`, `table_moves`, `payments`, `receipts`, `refunds` and `audit_log`. |
| R8 | A row that other rows point to is never deleted. It gets a `removed_at_ms` time. | History must still name the person, the table and the dish. |
| R9 | Every write to an order starts with `lock_order`, which runs `UPDATE orders SET updated_at_ms = :now WHERE id = :id`. | The update takes the row lock on Postgres and the write lock on SQLite. Two writes to one order then run one after the other on both databases. |
| R10 | A later migration adds a table, an index, or a column that is null or has a default. Anything else rebuilds the table in one migration: create the new table, copy, drop, rename. | SQLite cannot change a column or a check in place. So a check list, such as the order states, is complete from the start. |
| R11 | Money is added up in Rust with `Satang::sum`, never with SQL `SUM`. | Postgres returns `numeric` for a sum of `bigint`, which does not read into `i64`. `Satang::sum` also stops on an overflow. |

Column names follow one pattern: `_satang` is money, `_bp` is a rate, `_at_ms` is a time, and `_by` is a user ID.

## 1. Tables and relations

Every `_by` column is also a foreign key to `users.id`. The diagram leaves those lines out, so the path of an order stays readable.
The note on each primary key says which migration creates the table.
The same diagram as a picture: [db-tables.png](db-tables.png).

```mermaid
erDiagram
  users ||--o{ sessions : "signs in with"
  users |o--o{ audit_log : "acts in"
  dining_tables |o--o{ orders : "seats"
  orders ||--o{ order_items : "holds"
  menu_items ||--o{ order_items : "is copied into"
  order_items ||--o{ item_moves : "moves through"
  orders ||--o{ table_moves : "moves through"
  dining_tables ||--o{ table_moves : "from and to"
  orders ||--o| order_discounts : "gets"
  orders ||--o{ payments : "is paid by"
  orders ||--o| receipts : "is closed by"
  receipts ||--o| refunds : "is undone by"

  users {
    bigint id PK "T-08"
    text username UK "while not removed"
    text display_name
    text role
    text password_hash
    bigint created_at_ms
    bigint removed_at_ms
  }
  menu_items {
    bigint id PK "T-08"
    text name_th
    text name_en
    bigint price_satang
    boolean sold_out
    integer sort_order
    bigint created_at_ms
    bigint removed_at_ms
  }
  dining_tables {
    bigint id PK "T-08"
    text name UK "while not removed"
    text link_token UK
    integer sort_order
    bigint created_at_ms
    bigint removed_at_ms
  }
  orders {
    bigint id PK "T-08"
    bigint table_id FK "null for takeaway"
    text status
    bigint opened_by FK
    bigint opened_at_ms
    bigint updated_at_ms
    bigint closed_at_ms
    text trace_id
  }
  order_items {
    bigint id PK "T-08"
    bigint order_id FK
    bigint menu_item_id FK
    text name_th
    text name_en
    bigint unit_price_satang
    integer qty
    text note
    text status
    text client_id UK
    bigint added_by FK
    bigint added_at_ms
    text trace_id
  }
  item_moves {
    bigint id PK "T-08"
    bigint item_id FK
    text from_status
    text to_status
    text permission
    bigint moved_by FK
    text remark
    bigint moved_at_ms
    text trace_id
  }
  audit_log {
    bigint id PK "T-08"
    bigint at_ms
    bigint user_id FK
    text action
    text target
    text detail
    text trace_id
  }
  sessions {
    text token_hash PK "US-001"
    bigint user_id FK
    bigint created_at_ms
    bigint expires_at_ms
  }
  login_throttle {
    text username PK "US-001"
    integer failures
    bigint locked_until_ms
    bigint updated_at_ms
  }
  shop_settings {
    integer id PK "US-004"
    text shop_name
    integer service_rate_bp
    text vat_mode
    integer vat_rate_bp
    text promptpay_id
    bigint updated_by FK
    bigint updated_at_ms
  }
  table_moves {
    bigint id PK "US-012"
    bigint order_id FK
    bigint from_table_id FK
    bigint to_table_id FK
    text remark
    bigint moved_by FK
    bigint moved_at_ms
    text trace_id
  }
  order_discounts {
    bigint order_id PK, FK "US-013"
    bigint amount_satang
    text remark
    bigint given_by FK
    bigint given_at_ms
  }
  payments {
    bigint id PK "US-014"
    bigint order_id FK
    text client_id UK
    text method
    bigint amount_satang
    bigint received_satang
    bigint taken_by FK
    bigint paid_at_ms
    text trace_id
  }
  receipts {
    bigint id PK "US-014"
    bigint receipt_no UK
    bigint order_id FK, UK
    bigint subtotal_satang
    bigint discount_satang
    bigint service_satang
    bigint vat_satang
    bigint total_satang
    integer service_rate_bp
    text vat_mode
    integer vat_rate_bp
    bigint issued_by FK
    bigint issued_at_ms
    text trace_id
  }
  receipt_numbers {
    integer id PK "US-014, one row"
    bigint next_no
  }
  refunds {
    bigint receipt_id PK, FK "US-017"
    text remark
    bigint refunded_by FK
    bigint refunded_at_ms
    text trace_id
  }
```

| Table | Created by | Owner crate, the only one that writes it | Used by |
| --- | --- | --- | --- |
| `users` | T-08 | identity | US-001, US-002, every `_by` column |
| `menu_items` | T-08 | catalog | US-005, US-008, US-018 |
| `dining_tables` | T-08 | catalog | US-006, US-007, US-012, US-018 |
| `orders` | T-08 | ordering | US-007, US-009, US-012, US-014 |
| `order_items` | T-08 | ordering | US-008, US-010, US-011, US-019 |
| `item_moves` | T-08 | ordering | US-010, US-011, US-019 |
| `audit_log` | T-08 | kernel | US-001, US-002, US-004, US-021 |
| `sessions` | US-001 | kernel | US-001, US-002 |
| `login_throttle` | US-001 | kernel | US-001 |
| `shop_settings` | US-004 | kernel | US-004, US-013, US-015, US-016 |
| `table_moves` | US-012 | ordering | US-012 |
| `order_discounts` | US-013 | payment | US-013, US-014 |
| `payments` | US-014 | payment | US-014, US-015, US-020 |
| `receipts` | US-014 | payment | US-014, US-016, US-017, US-020 |
| `receipt_numbers` | US-014 | payment | US-014 |
| `refunds` | US-017 | payment | US-017, US-020 |

T-08 creates the tables whose columns hold the domain types that exist today: `Role`, `Satang`, `ItemStatus`, `Permission` and `TraceId`. T-08 adds one domain type, `OrderStatus` (`Open`, `Paid`, `Cancelled`), so every column it creates is parsed in one place.
The order tables need `users`, `menu_items` and `dining_tables` for their foreign keys, so T-08 creates those too. A later story may add a column to them (R10).

Some things are not stored at all.

| Thing | Where it lives | Why |
| --- | --- | --- |
| Thai or English choice, US-003 | The browser's `localStorage` | It belongs to one screen, not to a person. |
| PromptPay (พร้อมเพย์) QR text, US-015 | Made on each request by `PromptPayId::qr_text` | It depends on the amount left, which changes. |
| Amount left to pay | Computed in the payment transaction | `Bill::compute` minus the payments. A stored copy could disagree. |
| Live events, US-010 | Sent by the kernel after the commit | An event for a rolled-back write would be false. |

## 2. Each table

"Domain type" names the Rust type a column becomes. Section 5 says which function reads and writes each type.

### `users`

Created by T-08. A person who signs in: an employee (พนักงาน), a manager (ผู้จัดการ) or an admin (ผู้ดูแลระบบ).

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `UserId` | R3 |
| `username` | `text` | not null. Unique among rows with `removed_at_ms` null | `String`, lower case | Sign-in is not case sensitive, so identity stores the lower-case form, made in Rust. A removed person's name can be used again. |
| `display_name` | `text` | not null | `String` | Shown on receipts and in history. |
| `role` | `text` | not null. `CHECK` in `employee`, `manager`, `admin` | `Role` | Every request reads it with the session, so a new role works on the next request. |
| `password_hash` | `text` | not null. `CHECK` it starts with `$argon2id$` | `String` | The Argon2id text from US-001, such as `$argon2id$v=19$...`. The check refuses a plain password stored by mistake. |
| `created_at_ms` | `bigint` | not null | `DateTime<Utc>` | When the admin made the account. |
| `removed_at_ms` | `bigint` | null | `Option<DateTime<Utc>>` | R8. Not null means the admin removed the person in US-002. |

### `menu_items`

Created by T-08. One dish or drink on the menu.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `MenuItemId` | R3 |
| `name_th` | `text` | not null | `String` | The Thai name. |
| `name_en` | `text` | not null | `String` | The English name. |
| `price_satang` | `bigint` | not null. `CHECK >= 0` | `Satang` | R1. `Bill::compute` stops on a negative price. |
| `sold_out` | `boolean` | not null | `bool` | US-005. An employee can set it. |
| `sort_order` | `integer` | not null | `i32` | The order on the staff screen and the customer menu. |
| `created_at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `removed_at_ms` | `bigint` | null | `Option<DateTime<Utc>>` | R8. Old orders still point to the dish. |

### `dining_tables`

Created by T-08. One table in the shop. The name is `dining_tables` because `table` is a SQL keyword.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `TableId` | R3 |
| `name` | `text` | not null. Unique among rows with `removed_at_ms` null | `String` | Such as `A1` or `โต๊ะ 5`. |
| `link_token` | `text` | not null, unique | `String` | US-006. 32 random bytes in base64url. The customer link is `/t/{link_token}`. It is stored as plain text, so a manager can print the QR again. A manager can make a new token, which stops the old QR. |
| `sort_order` | `integer` | not null | `i32` | The order on the tables screen. |
| `created_at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `removed_at_ms` | `bigint` | null | `Option<DateTime<Utc>>` | R8 |

A stolen database gives the link tokens. With a token, a person can only send an order that staff must accept (US-019). So the token is not hashed.

### `orders`

Created by T-08. One visit: a table's order, or a takeaway (สั่งกลับบ้าน) order.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `OrderId` | R3 |
| `table_id` | `bigint` | null. Foreign key to `dining_tables` | `Option<TableId>` | Null is a takeaway order, US-009. US-012 changes it. |
| `status` | `text` | not null. `CHECK` in `open`, `paid`, `cancelled` | `OrderStatus`, new in `pos-domain` with T-08 | `cancelled` frees a table opened by mistake. No story names it yet. It is in the list now because of R10. |
| `opened_by` | `bigint` | null. Foreign key to `users` | `Option<UserId>` | Null means a customer opened it from the table link, US-019. |
| `opened_at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `updated_at_ms` | `bigint` | not null | `DateTime<Utc>` | R9. `lock_order` writes it. |
| `closed_at_ms` | `bigint` | null. `CHECK`: null exactly when `status` is `open` | `Option<DateTime<Utc>>` | When it was paid or cancelled. |
| `trace_id` | `text` | not null. `CHECK length = 32` | `TraceId` | R7. The request that opened it. A later change is found through its `table_moves`, `payments`, `receipts` or `audit_log` row. |

Index `one_open_order_per_table`: unique on `(table_id)` where `status = 'open'`. US-007 and US-012 rely on it.
Both databases treat nulls as different in a unique index, so many takeaway orders can be open at once.

### `order_items`

Created by T-08. One line on an order.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `ItemId` | R3 |
| `order_id` | `bigint` | not null. Foreign key to `orders` | `OrderId` | A line never moves to another order. |
| `menu_item_id` | `bigint` | not null. Foreign key to `menu_items` | `MenuItemId` | |
| `name_th` | `text` | not null | `String` | A copy of the menu name when the line was added. A later menu change does not change this bill. |
| `name_en` | `text` | not null | `String` | The same, in English. |
| `unit_price_satang` | `bigint` | not null. `CHECK >= 0` | `Satang`, in `BillLine` | R1. Copied from `menu_items` in the same transaction. The browser never sends a price, US-008. |
| `qty` | `integer` | not null. `CHECK` 1 to 999 | `u32`, in `BillLine` | |
| `note` | `text` | null | `Option<String>` | US-008, such as "no chili". |
| `status` | `text` | not null. `CHECK` in the 6 `ItemStatus` names | `ItemStatus` | T-05 |
| `client_id` | `text` | not null, unique | `Uuid` | US-008 and US-019. The browser makes one UUID for each line. A second send of the same line finds this row. |
| `added_by` | `bigint` | null. Foreign key to `users` | `Option<UserId>` | Null means a customer sent it from the table link, US-019. |
| `added_at_ms` | `bigint` | not null | `DateTime<Utc>` | The kitchen screen sorts by it. |
| `trace_id` | `text` | not null. `CHECK length = 32` | `TraceId` | R7 |

Indexes: `(order_id)`, `(status)` for the kitchen screen in US-010, and `(trace_id)`.

### `item_moves`

Created by T-08. One move of one line from one state to another. A row is one saved `AllowedMove`.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `i64` | R3 |
| `item_id` | `bigint` | not null. Foreign key to `order_items` | `ItemId` | |
| `from_status` | `text` | not null. `CHECK` in the 6 `ItemStatus` names | `ItemStatus` | `AllowedMove::from` |
| `to_status` | `text` | not null. `CHECK` in the 6 `ItemStatus` names | `ItemStatus` | `AllowedMove::to` |
| `permission` | `text` | not null. `CHECK` in the 10 `Permission` names | `Permission` | `AllowedMove::permission`. History shows that a void needed a manager. |
| `moved_by` | `bigint` | not null. Foreign key to `users` | `UserId` | Only staff move a line. A customer only sends it. |
| `remark` | `text` | null. `CHECK`: not blank when `to_status` is `voided` | `Option<String>` | US-011. A void needs a remark (หมายเหตุ). |
| `moved_at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `trace_id` | `text` | not null. `CHECK length = 32` | `TraceId` | `AllowedMove::trace_id`, R7 |

Indexes: `(item_id)` and `(trace_id)`.

### `audit_log`

Created by T-08. One thing a person did outside the order tables, or a sign-in event.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `i64` | R3 |
| `at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `user_id` | `bigint` | null. Foreign key to `users` | `Option<UserId>` | Null when nobody is signed in, such as a failed sign-in. |
| `action` | `text` | not null. No `CHECK` | `AuditAction`, new in `pos-kernel` with US-001 | Each story adds actions, such as `login_failed` or `user_removed`. A `CHECK` list would need a table copy each time, R10. |
| `target` | `text` | null | `String` | The row it changed, such as `users:12`. |
| `detail` | `text` | null | `String` | The old and the new value, for a person to read. Never a password or a token. |
| `trace_id` | `text` | not null. `CHECK length = 32` | `TraceId` | R7 |

Indexes: `(trace_id)` and `(at_ms)`.

### `sessions`

Created by US-001. One signed-in browser.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `token_hash` | `text` | primary key. `CHECK length = 64` | `String` | The SHA-256 of the cookie token, in hex. The database never holds the token itself, US-001. |
| `user_id` | `bigint` | not null. Foreign key to `users` | `UserId` | Index `(user_id)`, so US-002 can delete all sessions of one person. |
| `created_at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `expires_at_ms` | `bigint` | not null | `DateTime<Utc>` | 12 hours after sign-in, US-001. |

### `login_throttle`

Created by US-001. The failed sign-ins in a row for one username.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `username` | `text` | primary key. No foreign key | `String`, lower case | US-001 counts an unknown username the same way as a real one, so the guesser cannot tell them apart. |
| `failures` | `integer` | not null. `CHECK >= 0` | `u32` | Five in a row lock the name. Success sets it to 0. |
| `locked_until_ms` | `bigint` | null | `Option<DateTime<Utc>>` | 15 minutes after the fifth failure. |
| `updated_at_ms` | `bigint` | not null | `DateTime<Utc>` | A cleanup deletes rows older than one day. |

### `shop_settings`

Created by US-004. The shop's settings, one row only.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `integer` | primary key. `CHECK id = 1` | none | A second row cannot exist. |
| `shop_name` | `text` | not null | `String` | Shown on sign-in and on receipts. |
| `service_rate_bp` | `integer` | not null. `CHECK` 0 to 10,000 | `Rate` | R2. The service charge (ค่าบริการ). |
| `vat_mode` | `text` | not null. `CHECK` in `none`, `inside`, `on_top` | `VatMode`, with `vat_rate_bp` | VAT (ภาษีมูลค่าเพิ่ม) |
| `vat_rate_bp` | `integer` | not null. `CHECK` 0 to 10,000. `CHECK`: 0 when `vat_mode` is `none` | `Rate` inside `VatMode` | R2. `VatMode::None` holds no rate. |
| `promptpay_id` | `text` | null | `Option<PromptPayId>` | The receiver's digits. Null means the shop takes no PromptPay. `PromptPayId::parse` checks it before the write and again on each read. |
| `updated_by` | `bigint` | not null. Foreign key to `users` | `UserId` | The admin who saved it. |
| `updated_at_ms` | `bigint` | not null | `DateTime<Utc>` | |

US-004 adds `Rate::basis_points()` to `pos-domain`, because `Rate` hides its number today.

### `table_moves`

Created by US-012. One move of an order to another table. A set-back is one more move.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `i64` | R3 |
| `order_id` | `bigint` | not null. Foreign key to `orders` | `OrderId` | |
| `from_table_id` | `bigint` | not null. Foreign key to `dining_tables` | `TableId` | |
| `to_table_id` | `bigint` | not null. Foreign key to `dining_tables`. `CHECK` not equal to `from_table_id` | `TableId` | |
| `remark` | `text` | not null. `CHECK` not blank | `String` | US-012 asks why. |
| `moved_by` | `bigint` | not null. Foreign key to `users` | `UserId` | US-012 asks who. |
| `moved_at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `trace_id` | `text` | not null. `CHECK length = 32` | `TraceId` | R7 |

### `order_discounts`

Created by US-013. The discount (ส่วนลด) on one order.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `order_id` | `bigint` | primary key. Foreign key to `orders` | `OrderId` | One discount per order, because `Bill::compute` takes one. |
| `amount_satang` | `bigint` | not null. `CHECK > 0` | `Satang` | R1. The discount asked. `Bill::compute` lowers it when the subtotal is smaller. |
| `remark` | `text` | not null. `CHECK` not blank | `String` | US-013 |
| `given_by` | `bigint` | not null. Foreign key to `users` | `UserId` | A manager, by `Permission::ApplyDiscount`. |
| `given_at_ms` | `bigint` | not null | `DateTime<Utc>` | |

A new discount replaces the row. Each change writes an `audit_log` row with the old amount, R7.

### `payments`

Created by US-014. One amount paid toward one order.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `i64` | R3 |
| `order_id` | `bigint` | not null. Foreign key to `orders` | `OrderId` | An order may get a cash part and a PromptPay part. |
| `client_id` | `text` | not null, unique | `Uuid` | US-014. The browser makes it once for each press of Pay. |
| `method` | `text` | not null. `CHECK` in `cash`, `promptpay` | `PaymentMethod`, new in `pos-domain` with US-014 | |
| `amount_satang` | `bigint` | not null. `CHECK > 0` | `Satang` | R1. The part of the bill this payment covers. |
| `received_satang` | `bigint` | null. `CHECK`: with `cash` not null and at least `amount_satang`. With `promptpay` null | `Option<Satang>` | The cash handed over. The change is `received_satang - amount_satang`, so it is not stored. |
| `taken_by` | `bigint` | not null. Foreign key to `users` | `UserId` | For PromptPay, the person who saw the money arrive, US-015. |
| `paid_at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `trace_id` | `text` | not null. `CHECK length = 32` | `TraceId` | R7 |

Index: `(order_id)`.

### `receipts`

Created by US-014. The bill of a paid order, frozen when the last payment closes it.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `bigint` | primary key | `i64` | R3 |
| `receipt_no` | `bigint` | not null, unique. `CHECK > 0` | `i64` | The receipt (ใบเสร็จ) number printed in US-016. Taken from `receipt_numbers` in the same transaction. |
| `order_id` | `bigint` | not null, unique. Foreign key to `orders` | `OrderId` | One receipt per order. |
| `subtotal_satang` | `bigint` | not null. `CHECK >= 0` | `Satang`, `Bill::subtotal` | R1 |
| `discount_satang` | `bigint` | not null. `CHECK >= 0` | `Satang`, `Bill::discount` | |
| `service_satang` | `bigint` | not null. `CHECK >= 0` | `Satang`, `Bill::service` | |
| `vat_satang` | `bigint` | not null. `CHECK >= 0` | `Satang`, `Bill::vat` | |
| `total_satang` | `bigint` | not null. `CHECK >= 0` | `Satang`, `Bill::total` | US-020 adds these up. |
| `service_rate_bp` | `integer` | not null | `Rate` | The setting used, so a later settings change does not change an old receipt. |
| `vat_mode` | `text` | not null. Same `CHECK` as `shop_settings` | `VatMode`, with `vat_rate_bp` | The same reason. |
| `vat_rate_bp` | `integer` | not null | `Rate` inside `VatMode` | |
| `issued_by` | `bigint` | not null. Foreign key to `users` | `UserId` | |
| `issued_at_ms` | `bigint` | not null | `DateTime<Utc>` | The daily report (US-020) picks receipts by this time. |
| `trace_id` | `text` | not null. `CHECK length = 32` | `TraceId` | R7 |

Index: `(issued_at_ms)`.
Receipt numbers have no gaps. A key made by the database skips a number when a transaction rolls back, so the number comes from `receipt_numbers` instead.

### `receipt_numbers`

Created by US-014. The next receipt number, one row only.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `id` | `integer` | primary key. `CHECK id = 1` | none | A second row cannot exist. |
| `next_no` | `bigint` | not null. `CHECK > 0` | `i64` | The receipt transaction reads it and adds 1, after `lock_order`. A rollback gives the number back. |

### `refunds`

Created by US-017. The refund (คืนเงิน) of one whole receipt.

| Column | Type | Rule | Domain type | Why |
| --- | --- | --- | --- | --- |
| `receipt_id` | `bigint` | primary key. Foreign key to `receipts` | `i64` | One refund per receipt. A second refund of the same receipt hits the key. |
| `remark` | `text` | not null. `CHECK` not blank | `String` | US-017 |
| `refunded_by` | `bigint` | not null. Foreign key to `users` | `UserId` | A manager, by `Permission::Refund`. |
| `refunded_at_ms` | `bigint` | not null | `DateTime<Utc>` | |
| `trace_id` | `text` | not null. `CHECK length = 32` | `TraceId` | R7 |

## 3. How each "done when" is kept

| Story | Done when | Kept by | Kind |
| --- | --- | --- | --- |
| US-001 | Five failures in a row lock the name | `INSERT INTO login_throttle ... ON CONFLICT (username) DO UPDATE SET failures = login_throttle.failures + 1`. Then a read of the row, in the same transaction. One statement adds 1, so five parallel tries count as five on both databases. | One statement in a transaction |
| US-001 | The database holds neither the password nor the cookie | Only `users.password_hash` and `sessions.token_hash` exist. No column can hold the plain value. | Columns |
| US-001 | After sign-out the old cookie is refused | Sign-out deletes the `sessions` row. | Key |
| US-002 | A removed person loses access on the next request | Each request reads its session with `sessions JOIN users WHERE token_hash = :hash AND expires_at_ms > :now AND users.removed_at_ms IS NULL`. Removal also deletes the person's sessions, in the same transaction as its `audit_log` row. | Step in the request |
| US-004 | A PromptPay ID with a wrong check digit is refused | `PromptPayId::parse` runs before the write. The read parses the text again. | Step before the write |
| US-005 | A sold-out item cannot be ordered | After `lock_order`, the add-items transaction reads `menu_items.sold_out` and `removed_at_ms` for each line, and refuses the send. | Step in a transaction |
| US-006 | Each table has its own secret link | Unique `dining_tables.link_token`. | Unique index |
| US-007 | Two people opening one table at once get one order | `INSERT INTO orders ... ON CONFLICT DO NOTHING`, then read the open order of the table in the same transaction. `one_open_order_per_table` lets one insert through, and both people get that order. Nothing raises an error, so the Postgres transaction stays usable. | Partial unique index |
| US-008 | Sending twice adds the dish once | Unique `order_items.client_id`. The insert uses `ON CONFLICT (client_id) DO NOTHING`, then reads the lines by `client_id`. A line found on another order means the browser reused an ID, and the answer is `409`. | Unique index |
| US-008 | The server reads prices from its own menu | The insert copies `price_satang` from `menu_items` in the same transaction. The request has no price field. | Step in a transaction |
| US-009 | A takeaway order needs no table | `orders.table_id` is null. | Null column |
| US-010 | A new dish appears within 2 seconds | Index on `order_items.status`. The kernel sends the live event after the commit. | Index and order of steps |
| US-011 | A started dish needs a manager | After `lock_order`, the code reads the line, calls `ItemStatus::check_move`, then `role.can(permission)`. The `item_moves` row keeps the permission. The `CHECK` refuses a void with no remark. | Step in a transaction, and a check |
| US-012 | The history shows both changes, who and why | Each move and each set-back adds one `table_moves` row, with a not-blank `remark` and a not-null `moved_by`. The same transaction changes `orders.table_id`. A move to a table with an open order breaks `one_open_order_per_table`. The transaction rolls back and the person sees "table busy". | Rows in one transaction, and a partial unique index |
| US-013 | A discount needs a remark | `order_discounts.remark` is not null and not blank. | Check |
| US-014 | Paying twice with one request records one payment | Unique `payments.client_id`. After `lock_order`, the transaction reads the payment by `client_id`. When it exists for this order, it returns that payment's answer and writes nothing. For another order, the answer is `409`. | Unique index and a step in a transaction |
| US-014 | A payment closes the order and frees the table together | One transaction inserts the payment. When the payments reach `Bill::total`, it also inserts the `receipts` row and sets `orders.status` to `paid`. The partial index then no longer counts the order, so the table is free. | One transaction |
| US-015 | The QR asks for the exact amount left | After `lock_order`, the code computes `Bill::compute` minus the payments, added with `Satang::sum` (R11). Nothing stores the amount left. | Step in a transaction |
| US-017 | The report no longer counts the sale | The report reads `receipts` with no `refunds` row. The primary key `refunds.receipt_id` allows one refund. | Key and query |
| US-019 | Nothing reaches the kitchen or the bill until staff accept it | The line is saved as `requested`. The kitchen query lists only `queued`, `cooking` and `ready`. The bill uses `ItemStatus::is_billed`. | Status column |
| US-020 | Totals equal the sum of the receipts | The report reads `receipts.total_satang`, the same rows that US-016 prints, and adds them with `Satang::sum` (R11). | Query on frozen rows |
| US-021 | Searching a trace ID finds every row of that request | R7. Each history table has `trace_id` with an index. The search runs one query per table in `pos_db::TRACED_TABLES`. A test fails when a table has a `trace_id` column and is missing from that list. | Column, index and test |
| T-08 | The same tests pass on Postgres and SQLite | Section 7. | Tests |

## 4. What works on both databases

| Use | Why it is safe |
| --- | --- |
| `bigint`, `integer`, `text`, `boolean` | SeaORM maps each to one Rust type on both. A SQLite `integer` holds 64 bits. |
| Primary key, foreign key, unique, `CHECK` | Both enforce them. SQLite checks foreign keys only with `foreign_keys = ON`, so `connect` turns it on for each connection. |
| A partial unique index, `CREATE UNIQUE INDEX ... WHERE status = 'open'` | Both accept the same SQL text. |
| `INSERT ... ON CONFLICT DO NOTHING` and `DO UPDATE` | Postgres 9.5 and SQLite 3.24 and later. SeaORM writes it with `OnConflict`. |
| Telling a unique-index error apart | `DbErr::sql_err()` gives `SqlErr::UniqueConstraintViolation` on both. |
| `length`, `trim`, `lower` in a `CHECK` | Same name and the same meaning on both. |
| `begin`, `commit`, `rollback` | Both. A table change inside a transaction also rolls back on both. |

| Avoid | Because | Instead |
| --- | --- | --- |
| `SELECT ... FOR UPDATE` | SQLite has no row lock. | R9. The first statement in the transaction is a write. |
| Enum types | SQLite has none. | R4 |
| `numeric` or `real` for money | SQLite has no exact decimal. | R1 |
| `timestamptz`, `now()`, `CURRENT_TIMESTAMP`, time zone functions | SQLite has no time type, and each database writes a different format. | R5, R6 |
| `ALTER TABLE` beyond adding a column | SQLite cannot change a column or a check in place. | R10 |
| `RETURNING` | SeaORM needs a separate feature for it on SQLite. | Read the row after the write, in the same transaction. |
| `jsonb` queries, arrays, `ILIKE`, `citext` | Postgres only. | `audit_log.detail` is plain text. Usernames are stored in lower case. |
| `SUM` of money | Postgres returns `numeric`. | R11 |
| `lower()` | SQLite changes only the letters A to Z. | Rust makes the lower-case username. |
| Triggers and stored procedures | Each database writes them in its own language. | Rules stay in Rust, in `pos-domain`. |
| `LISTEN` and `NOTIFY` | Postgres only. | The kernel sends live events after the commit. |
| `SERIALIZABLE` with retry loops | SQLite is always serializable. Postgres defaults to read committed. | R9 and unique indexes give the same result on both at the default level. |
| `sqlite::memory:` in tests | Each connection gets its own empty database, so two connections never meet. | A temporary file for each test. |

SQLite settings that `connect` sets on each connection: `foreign_keys = ON`, `journal_mode = WAL` so readers do not wait for a writer, `busy_timeout = 5000` so a second writer waits up to 5 seconds instead of failing, and `synchronous = FULL` so a committed payment survives a power cut.

A `CHECK` that meets a null passes on both databases. So a check on a column that may be null names the null case, such as `to_status <> 'voided' OR (remark IS NOT NULL AND length(trim(remark)) > 0)`.
SeaORM passes them through `ConnectOptions::map_sqlx_sqlite_opts`.

## 5. Crates and modules

Business rules stay in `pos-domain`. `pos-db` knows tables and columns, and nothing about HTTP or about who may do what.

```text
backend/crates/db/                package pos-db, depends on pos-domain
  Cargo.toml                      sea-orm with sqlx-postgres, sqlx-sqlite, runtime-tokio and with-chrono. sea-orm-migration.
  src/lib.rs                      connect, migrate, is_unique_violation, lock_order
  src/id.rs                       UserId, MenuItemId, TableId, OrderId, ItemId
  src/column.rs                   each domain type to its column and back, and BadRow
  src/entity/mod.rs               one module per table
  src/entity/users.rs             and menu_items.rs, dining_tables.rs, orders.rs, order_items.rs, item_moves.rs, audit_log.rs
  src/migration/mod.rs            Migrator, the list of migrations in order
  src/migration/m20261208_000001_t08_core.rs
  src/test_db.rs                  test_databases() and TestDb, behind the feature test-util
  tests/schema.rs                 the T-08 tests of section 7
```

An entity holds plain Rust values, such as `status: String` and `price_satang: i64`.
The service function that reads a row turns each value into its domain type with `column`, right after the query. Nothing else reads an entity's text columns.

### Main functions of `pos-db`

```rust
// lib.rs
pub async fn connect(url: &str) -> Result<DatabaseConnection, DbErr>;
pub async fn migrate(db: &DatabaseConnection) -> Result<(), DbErr>;
pub fn is_unique_violation(err: &DbErr) -> bool;
/// R9. Returns the order row after the lock. `DbErr::RecordNotFound` when no order has this ID.
pub async fn lock_order(tx: &DatabaseTransaction, id: OrderId, now: DateTime<Utc>) -> Result<orders::Model, DbErr>;
/// Every table with a trace_id column, for the US-021 search.
pub const TRACED_TABLES: &[&str];

// column.rs
pub struct BadRow { pub what: &'static str, pub text: String }
pub fn trace_id(text: &str) -> Result<TraceId, BadRow>;
pub fn role(text: &str) -> Result<Role, BadRow>;
pub fn role_text(role: Role) -> &'static str;
pub fn item_status(text: &str) -> Result<ItemStatus, BadRow>;
pub fn item_status_text(status: ItemStatus) -> &'static str;
pub fn permission(text: &str) -> Result<Permission, BadRow>;
pub fn permission_text(permission: Permission) -> &'static str;
pub fn order_status(text: &str) -> Result<OrderStatus, BadRow>;
pub fn order_status_text(status: OrderStatus) -> &'static str;
pub fn time(ms: i64) -> Result<DateTime<Utc>, BadRow>;
pub fn time_ms(time: DateTime<Utc>) -> i64;
pub fn client_id(text: &str) -> Result<Uuid, BadRow>;

// test_db.rs
pub struct TestDb { pub kind: DbKind, pub db: DatabaseConnection, /* the SQLite folder */ }
pub async fn test_databases() -> Vec<TestDb>;
```

### Class diagram of `pos-db`

```mermaid
classDiagram
  direction LR

  class lib {
    <<module, lib.rs>>
    +TRACED_TABLES: list of table names
    +connect(url)$ Result~DatabaseConnection, DbErr~
    +migrate(db)$ Result~unit, DbErr~
    +is_unique_violation(err)$ bool
    +lock_order(tx, OrderId, now)$ Result~orders Model, DbErr~
  }

  class column {
    <<module, column.rs>>
    +ALL_ROLES, ALL_ORDER_STATUSES, ALL_ITEM_STATUSES, ALL_PERMISSIONS
    +role(text)$ Result~Role, BadRow~
    +role_text(Role)$ str
    +order_status(text)$ Result~OrderStatus, BadRow~
    +order_status_text(OrderStatus)$ str
    +item_status(text)$ Result~ItemStatus, BadRow~
    +item_status_text(ItemStatus)$ str
    +permission(text)$ Result~Permission, BadRow~
    +permission_text(Permission)$ str
    +trace_id(text)$ Result~TraceId, BadRow~
    +client_id(text)$ Result~Uuid, BadRow~
    +time(ms)$ Result~DateTime, BadRow~
    +time_ms(DateTime)$ i64
  }

  class BadRow {
    <<struct, column.rs>>
    +what: str
    +text: String
  }

  class OrderId {
    <<struct, id.rs>>
    +i64 0
  }
  note for OrderId "UserId, MenuItemId, TableId and ItemId have the same shape"

  class entity {
    <<modules, entity/>>
    users
    menu_items
    dining_tables
    orders
    order_items
    item_moves
    audit_log
  }

  class Migrator {
    <<struct, migration/mod.rs>>
    +migrations()$ list, oldest first
  }

  class T08Core {
    <<struct, m20261208_000001_t08_core.rs>>
    +up(manager) 7 tables and 10 indexes
    +use_transaction() Some true
  }

  class TestDb {
    <<struct, test_db.rs, feature test-util>>
    +kind: DbKind
    +db: DatabaseConnection
    +test_databases()$ list of TestDb
  }

  class DbKind {
    <<enum, test_db.rs>>
    Sqlite
    Postgres
  }

  lib ..> Migrator : migrate runs
  Migrator *-- T08Core : lists
  lib ..> OrderId : lock_order takes
  lib ..> entity : lock_order returns an orders row
  column ..> BadRow : refuses with
  TestDb *-- DbKind : kind
  TestDb ..> lib : connect and migrate
```

The same diagram as a picture: [db-classes.png](db-classes.png).
`column` reads and writes the `pos-domain` types `Role`, `OrderStatus`, `ItemStatus`, `Permission` and `TraceId`.

### Each domain type and its column

| Domain type | Columns | Read with | Written with |
| --- | --- | --- | --- |
| `Satang` | every `_satang` column | `Satang(value)` | `amount.0` |
| `TraceId` | every `trace_id` | `column::trace_id`, which calls `TraceId::parse` | `trace_id.to_string()` |
| `Role` | `users.role` | `column::role` | `column::role_text` |
| `ItemStatus` | `order_items.status`, `item_moves.from_status`, `item_moves.to_status` | `column::item_status` | `column::item_status_text` |
| `Permission` | `item_moves.permission` | `column::permission` | `column::permission_text` |
| `Uuid` | every `client_id` | `column::client_id` | `uuid.to_string()`, lower case with dashes |
| `UserId`, `OrderId` and the other IDs | every `id` and foreign key | `OrderId(value)` | `id.0` |
| `Rate`, `VatMode` | `_bp` columns, `vat_mode` | `column::rate`, `column::vat_mode`, added by US-004 | `column::vat_mode_columns`, added by US-004 |
| `PromptPayId` | `shop_settings.promptpay_id` | `PromptPayId::parse`, US-004 | `id.digits()` |
| `OrderStatus` | `orders.status` | `column::order_status` | `column::order_status_text` |
| `DateTime<Utc>` | every `_at_ms` column | `column::time` | `column::time_ms` |
| `PaymentMethod` | `payments.method` | `column::payment_method`, added by US-014 | `column::payment_method_text` |

A `BadRow` means the database holds a value that the code never writes. The handler turns it into an `internal` error. The log line has the trace ID, `what` and `text`.
The text names, such as `void_started_item`, live in `column.rs` and nowhere else. They must never change, because old rows hold them.
A T-08 test writes every variant of every enum and reads it back on both databases. The same test proves that the `CHECK` lists hold every name.

### A service function, for example

Each service crate arrives with its first story. Each one takes the trace ID and the time from the handler.

```rust
// ordering, US-007
pub async fn open_order(db: &DatabaseConnection, table: TableId, by: &Staff, trace_id: &TraceId, now: DateTime<Utc>) -> Result<OrderId, AppError>;

// ordering, US-011
pub async fn move_item(db: &DatabaseConnection, item: ItemId, to: ItemStatus, by: &Staff, remark: Option<&str>, trace_id: &TraceId, now: DateTime<Utc>) -> Result<AllowedMove, AppError>;
```

`Staff` is the signed-in person, an ID and a `Role`. US-001 adds it to the kernel.
The handler reads `Utc::now()` once per request and passes it down. A test passes a fixed time.

## 6. One write: a manager voids a dish that is cooking

The move and its history row are saved together, or neither is saved.

```mermaid
sequenceDiagram
  participant B as Browser
  participant H as ordering move_item
  participant D as pos-domain
  participant DB as Database
  participant K as Kernel live events

  B->>H: POST /api/items/77/move, to voided, remark, traceparent
  H->>DB: SELECT order_id FROM order_items WHERE id = 77
  DB-->>H: order 12
  H->>DB: BEGIN
  H->>DB: lock_order, UPDATE orders SET updated_at_ms = now WHERE id = 12
  Note over DB: Another write to order 12 waits here until COMMIT
  H->>DB: SELECT status FROM order_items WHERE id = 77
  DB-->>H: cooking
  H->>D: Cooking.check_move(Voided, trace_id)
  D-->>H: AllowedMove, needs VoidStartedItem
  H->>D: staff.role.can(VoidStartedItem)
  D-->>H: true for a manager
  alt the move is refused, or the role lacks the permission
    H->>DB: ROLLBACK
    H-->>B: error body with the trace ID
  else allowed
    H->>DB: UPDATE order_items SET status = voided WHERE id = 77
    H->>DB: INSERT item_moves with cooking, voided, void_started_item, manager, remark, trace_id, now
    H->>DB: COMMIT
    H->>K: item 77 voided, with the trace ID
    H-->>B: 200 with the x-trace-id header
  end
```

The first `SELECT` runs before the lock. That is safe, because a line never moves to another order.
The status is read after the lock, so a cook's tap that arrives at the same time is either before this move or after it, never in between.

## 7. Migrations

### Add a migration

1. Add a file `src/migration/m<date>_<number>_<story>.rs`, such as `m20270110_000001_us001_sign_in.rs`.
2. Write each table and each index as one SQL text, run with `execute_unprepared`. The same text runs on both databases. Only the primary key differs: `{id}` becomes `bigint GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY` on Postgres and `INTEGER PRIMARY KEY` on SQLite. A reviewer reads the table as it is on this page.
3. Add the migration to the end of the list in `Migrator::migrations()`.
4. Add one entity file for each new table.
5. Add tests in `tests/` that use `test_databases()`.
6. Update this page in the same pull request.

A merged migration never changes. A fix is a new migration.
There is no `down` migration. A shop goes back by restoring a backup.

### Run

The server will call `pos_db::migrate` at start, before it listens. T-09 is merged without a database, so a small task after T-08 wires this, with `POS_DATABASE_URL` and Postgres in Compose.
sea-orm-migration writes each applied migration to the table `seaql_migrations`, so a second start does nothing.
sea-orm-migration runs a migration in a transaction only on Postgres by default. Each of our migrations sets `use_transaction()` to `Some(true)`, so SQLite also runs it in one transaction. A failed migration leaves the database as it was, and the server stops with exit code 1.

On SQLite, `migrate` will first write a copy with `VACUUM INTO 'pos.db.before-<migration>'` when a migration waits on a database that already has data. A one-computer shop then has an undo.
T-08 has one migration, so this case cannot happen yet. The second migration, in US-001, adds the copy and its test.

### Test on both databases

`test_databases()` gives a fresh, migrated database of each kind.

| Kind | Where it comes from | When |
| --- | --- | --- |
| SQLite | A new file in a temporary folder | Always |
| Postgres | `CREATE DATABASE pos_test_<random>` on the server in `POS_TEST_POSTGRES_URL` | When the variable is set |

CI sets `POS_TEST_POSTGRES_URL` with a `postgres:17` service in `.github/workflows/backend.yml`.
When `CI` is set and the URL is missing, the helper fails the test, so CI never skips Postgres without a sign.
Each test loops over the databases and names the database kind in its failure message.

The T-08 tests:

| Test | Proves |
| --- | --- |
| `ok_migrate_twice_changes_nothing` | A second start runs no migration. |
| `ok_ids_count_up_from_one` | Both databases make `bigint` keys. SQLite makes them only for `integer primary key`. |
| `ok_money_keeps_zero_and_i64_max` | `Satang(0)` and `Satang(i64::MAX)` come back unchanged. A negative price is refused, so `i64::MIN` cannot be stored in a T-08 table. |
| `ok_time_keeps_its_milliseconds` | A `DateTime<Utc>` with milliseconds comes back equal on both databases. |
| `ok_every_enum_name_round_trips` | Each `Role`, `ItemStatus`, `Permission` and `OrderStatus` is written, accepted by its `CHECK`, and read back. |
| `ng_unknown_status_text_is_refused` | The `CHECK` list refuses `"done"`. |
| `ng_second_open_order_on_one_table_is_refused` | `one_open_order_per_table`. Two open takeaway orders are fine. |
| `ok_paid_order_frees_its_table` | After `status = 'paid'` a new order on that table is accepted. |
| `ng_same_client_id_twice_is_refused` | Unique `order_items.client_id`, and `is_unique_violation` says so. |
| `ng_void_without_remark_is_refused` | The `item_moves` check. |
| `ng_line_for_a_missing_order_is_refused` | Foreign keys are on, on SQLite too. |
| `ng_two_active_users_with_one_name_are_refused` | The partial unique index on `username`. A removed person's name is free again. |
| `ok_lock_order_makes_the_second_writer_wait` | Two tasks lock one order. The second sees the first one's write. |
| `ok_trace_id_finds_each_t08_row` | One trace ID finds its `orders`, `order_items`, `item_moves` and `audit_log` rows. |
| `ok_traced_tables_lists_every_trace_column` | Every entity with a `trace_id` column is in `TRACED_TABLES`. |

## 8. Alternatives I rejected

| Alternative | Why I rejected it |
| --- | --- |
| Create all 16 tables in T-08 | Only US-001 has a full story. Each story knows its table best when its own issue is written. T-08 creates the tables whose domain types exist today. |
| UUID primary keys | A `bigint` is shorter to read and to say. The two places that need a browser-made ID, `order_items` and `payments`, have a separate `client_id`. |
| Postgres enum types, or SeaORM `ActiveEnum` | SQLite has no enum. `ActiveEnum` needs a second copy of each domain enum in `pos-db`, plus conversions. `column.rs` does the same job with one `match` each way. |
| `Satang` and `ItemStatus` directly in the entities | `pos-domain` would depend on SeaORM, and it must know nothing about SQL. Rust does not allow `pos-db` to add SeaORM traits to `pos-domain` types. |
| Tables made from the entities with `Schema::create_table_from_entity` | Entities cannot describe a partial index or a `CHECK`. A merged migration must stay fixed while the entities change. |
| `SELECT ... FOR UPDATE`, or a version number with retries | SQLite has no `FOR UPDATE`. Retries add a loop to every write. One `UPDATE` first, R9, works the same on both. |
| One `order_events` table for item moves and table moves | Each kind would leave half the columns null, and each check would depend on the kind. Two narrow tables have every column not null. |
| The failure count on the `users` row | US-001 must count an unknown username in the same way. `login_throttle` covers both with one rule. |
| A shared table of request IDs and saved answers for every write | Only US-008 and US-014 need it. A unique `client_id` on the row they write is smaller and is checked by the database. |
| `trace_id` as a `uuid` column | Postgres stores a `uuid` in binary and SQLite as a blob. A `text` column reads the same in both consoles, and support types the same 32 digits they see on the screen. |
| Hashing the table link token | The manager must be able to print the QR again. The token only lets a person send an order that staff must accept. |

## Open questions for the owner

The owner agreed with this page as written. The T-08 code follows the suggestion in two questions: orders keep `cancelled`, and a removed person's username can be used again. Each other question waits for its story.

| Question | Story |
| --- | --- |
| Who creates the first admin account on a new shop? I suggest the server creates it at first start from a password in an environment variable. | US-001, or the task that wires the database into the server |
| Does the menu need categories, such as drinks and dishes? It would be two new tables, `menu_categories` and a link table to `menu_items`, so T-08 does not need to know now. | US-005 |
| A refund on a later day changes the report of the sale's day. Is that what you want, or should the refund show on its own day? | US-017, US-020 |
| Keep the `cancelled` order status for a table opened by mistake? | No story yet |
| A removed person's username can be used again for a new person. Or should it stay taken, so history never shows two people with one name? | US-002 |
| The report day runs from midnight to midnight, Bangkok time. Or does the shop's day end at another hour, such as 4 a.m.? | US-020 |

## How this page was made

Two designers wrote this page from the same brief, and a third model judged both. The judge preferred design B. The owner judges first on how easily a person can read the page, so design A is the base, and these parts of B were added.

| From design B | Where |
| --- | --- |
| Time as `bigint` milliseconds, not `timestamptz` | R6 |
| A later migration may add a column, not only a table | R10 |
| Money added up in Rust, not with SQL `SUM` | R11 |
| `ON CONFLICT DO NOTHING` for one order per table, so no error breaks the transaction | US-007 |
| `409` when a repeated `client_id` belongs to another order | US-008, US-014 |
| `TRACED_TABLES` and its test | US-021 |
| Receipt numbers without gaps, from `receipt_numbers` | US-014 |
| `CHECK` that a password hash starts with `$argon2id$` | `users` |
| `synchronous = FULL`, the null trap in a `CHECK`, and a backup before a migration on SQLite | Sections 4 and 7 |
| Two more questions for the owner | Open questions |

The judge also found a wrong claim in A: a migration runs in a transaction on SQLite only when it asks for one. Section 7 now says so.

Not taken from B: UUID keys made by the browser (a `bigint` is easier to read and say, and `client_id` does the same job), a `kind` column on orders (a null table already means takeaway), and `shop_settings` in T-08 (its story, US-004, creates it).
