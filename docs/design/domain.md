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

  class PromptPayId {
    <<struct, promptpay.rs>>
    -PromptPayKind kind
    -String digits
    +parse(raw: &str)$ Result~PromptPayId, PromptPayIdError~
    +kind() PromptPayKind
    +digits() &str
    +qr_text(amount: Satang) Result~String, PromptPayAmountError~
  }

  class PromptPayKind {
    <<enum, promptpay.rs>>
    Mobile
    TaxId
    EWallet
  }

  class PromptPayIdError {
    <<enum, promptpay.rs>>
    BadFormat
    BadCheckDigit
  }

  class PromptPayAmountError {
    <<enum, promptpay.rs>>
    ZeroOrNegative
    TooLarge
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
  PromptPayId *-- PromptPayKind : kind
  PromptPayId ..> PromptPayIdError : parse refuses with
  PromptPayId ..> PromptPayAmountError : qr_text refuses with
  PromptPayId ..> Satang : qr_text reads amount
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
| `PromptPayId` | `promptpay.rs` | A checked PromptPay (พร้อมเพย์) receiver, and the QR text for an amount. | Only `parse` makes one, so a QR never gets an unchecked receiver. |
| `PromptPayKind` | `promptpay.rs` | Mobile, tax ID or e-wallet. | Each kind goes in its own sub-field of field 29. |
| `PromptPayIdError` | `promptpay.rs` | Why `parse` refused: wrong format, or wrong check digit. | A screen shows a different text for each reason. |
| `PromptPayAmountError` | `promptpay.rs` | Why `qr_text` refused: zero or less, or too large. | A bill with nothing left to pay needs no QR. |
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

## How `PromptPayId` is used

```mermaid
flowchart TD
  A["Admin types the receiver, such as 080-123 4567"] --> B["PromptPayId::parse"]
  B -- "Err(BadFormat) or Err(BadCheckDigit)" --> X["Settings screen shows the reason"]
  B -- "Ok(PromptPayId)" --> C["Cashier opens the bill, amount left = 117.70"]
  C --> D["id.qr_text(Satang(11770))"]
  D -- "Err(ZeroOrNegative) or Err(TooLarge)" --> Y["No QR is shown"]
  D -- "Ok(text)" --> E["Screen draws the text as a QR"]
  E --> F["Customer scans with a bank app and pays 117.70"]
```

`qr_text` writes the EMVCo fields in this order: `00` version, `01` dynamic QR, `29` receiver, `58` country `TH`, `53` currency `764` (baht, บาท), `54` amount, `63` CRC. `promptpay.rs` explains each field.

## Not here yet

| Type | Comes with |
| --- | --- |
| `ItemStatus` | T-05 |
