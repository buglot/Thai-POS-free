# Domain crate: class diagram

The `pos-domain` crate holds the business rules. It has no I/O: nothing in it knows about HTTP or SQL.
Read this page first when you come back to the code. Then read the file named in each box.

Rule: a pull request that adds or changes a public type in `pos-domain` updates this page in the same pull request.

## All public types

Rust has no classes. Each box is a `struct` or an `enum`. A `+` marks something public, a `-` something private.
An underline marks something that belongs to the type, not to one value, such as `Satang::ZERO`.
Mermaid cannot draw `Inside(Rate)` in an enum box, so it shows `Inside<Rate>`. Both mean the variant holds a `Rate`.

```mermaid
classDiagram
  direction LR

  class Satang {
    <<struct, money.rs>>
    +i64 amount, the tuple field .0
    +Satang ZERO$
    +times(qty: u32) Satang
    +ratio(numerator: u32, denominator: NonZeroU32) Satang
    +add(Satang) Satang
    +sub(Satang) Satang
    +sum(Iterator~Satang~) Satang
    +to_string() String
  }

  class Rate {
    <<struct, bill.rs>>
    -u32 basis_points, the tuple field .0
    +Rate ZERO$
    +from_basis_points(u32)$ Option~Rate~
    -of(Satang) Satang
    -included_in(Satang) Satang
  }

  class VatMode {
    <<enum, bill.rs>>
    None
    Inside~Rate~
    OnTop~Rate~
  }

  class BillLine {
    <<struct, bill.rs>>
    +Satang unit_price
    +u32 qty
  }

  class Bill {
    <<struct, bill.rs>>
    +Satang subtotal
    +Satang discount
    +Satang service
    +Satang vat
    +Satang total
    +compute(lines, discount_asked, service_rate, vat_mode)$ Bill
  }

  class Role {
    <<enum, role.rs>>
    Employee
    Manager
    Admin
    +can(Permission) bool
  }

  class Permission {
    <<enum, role.rs>>
    Operate
    VoidStartedItem
    ApplyDiscount
    Refund
    ManageMenu
    ManageTables
    ViewReports
    ManageUsers
    ManageSettings
    ViewAudit
    -lowest_role() Role
  }

  VatMode o-- Rate : holds
  BillLine *-- Satang : unit_price
  Bill *-- Satang : 5 amounts
  Bill ..> BillLine : compute reads
  Bill ..> Rate : compute reads service_rate
  Bill ..> VatMode : compute reads
  Rate ..> Satang : ratio
  Role ..> Permission : can
```

The same diagram as a picture, for places that cannot draw Mermaid, such as a pull request description: [`domain-classes.png`](domain-classes.png). When you change the diagram above, render the picture again.

| Arrow | Meaning |
| --- | --- |
| `*--` | Is made of. A `Bill` is five `Satang` amounts. |
| `o--` | Holds. `VatMode::Inside` and `VatMode::OnTop` each hold a `Rate`. |
| `..>` | Uses. `Bill::compute` reads lines, a rate and a VAT mode. |

## Types in one line each

| Type | File | What it is | Rule it keeps |
| --- | --- | --- | --- |
| `Satang` | `money.rs` | Money in whole satang (สตางค์). 100 satang are 1 baht (บาท). | Never a float. An overflow stops instead of giving a wrong amount. |
| `Rate` | `bill.rs` | A percentage in basis points. 700 is 7%. | Only 0% to 100%. `from_basis_points` gives `None` above that. |
| `VatMode` | `bill.rs` | How VAT (ภาษีมูลค่าเพิ่ม) is charged: none, inside the price, or on top. | A VAT rate cannot exist without its mode. |
| `BillLine` | `bill.rs` | One order row: unit price and quantity. | The quantity cannot be negative. |
| `Bill` | `bill.rs` | The result: subtotal, discount (ส่วนลด), service charge (ค่าบริการ), VAT and total. | The total is never below zero. |
| `Role` | `role.rs` | Employee (พนักงาน), Manager (ผู้จัดการ), Admin (ผู้ดูแลระบบ). | A higher role can do all that a lower role can. |
| `Permission` | `role.rs` | One thing a person may do, such as `Refund`. | Code asks `role.can(permission)`, never "is this a manager?". |

## How `Bill::compute` works

```mermaid
flowchart TD
  A[lines, discount_asked, service_rate, vat_mode] --> B{price or discount below zero?}
  B -- yes --> X[stop: panic]
  B -- no --> C["subtotal = sum of unit_price x qty"]
  C --> D["discount = discount_asked, but at most subtotal"]
  D --> E["net = subtotal - discount"]
  E --> F["service = service_rate of net"]
  F --> G["base = net + service"]
  G --> H{vat_mode}
  H -- None --> I["vat = 0, total = base"]
  H -- Inside --> J["vat = base x rate / (10,000 + rate), total = base"]
  H -- OnTop --> K["vat = base x rate / 10,000, total = base + vat"]
```

Example with VAT on top: one dish at 100.00 baht (บาท), 10% service charge, 7% VAT.

| Step | Amount |
| --- | --- |
| Subtotal | 100.00 |
| Service charge, 10% of 100.00 | 10.00 |
| Base | 110.00 |
| VAT, 7% of 110.00 | 7.70 |
| Total | 117.70 |

## Not here yet

| Type | Comes with |
| --- | --- |
| `PromptPayId` and its errors | PR #12, T-06 |
| `ItemStatus` | T-05 |
