# Show Database Schema

This document defines the SQLite schema for a Car Show Register show
database. Each show database file stores all settings, prices, people, and
registration items for one car show. Keep this file up to date with every
schema change.

> `show-storage` initializes schema version 2, enables `PRAGMA foreign_keys =
> ON`, upgrades supported lower schema versions (`0` to `2`, and `1` to `2`),
> rejects negative `PRAGMA user_version` values as invalid databases, and
> rejects higher schema versions. `registration-core` implements the data model
> rules and dynamic fee calculation. `desktop-ui` implements the show
> configuration and registration forms. `report-printing` formats and prints
> reports through the native print dialog.

## Entity-Relationship Diagram

```mermaid
erDiagram
    show_settings {
        INTEGER id PK "Singleton row identifier (always 1)"
        TEXT show_name "Optional show name (NULL when empty or whitespace-only)"
        TEXT start_date "Optional ISO-8601 start date YYYY-MM-DD (paired with end_date)"
        TEXT end_date "Optional ISO-8601 end date YYYY-MM-DD (paired with start_date, >= start_date)"
        INTEGER next_car_number "Next sequential car number to assign (starts at 1, never reused)"
        INTEGER member_vehicle_fee_cents "Unit registration fee per vehicle for local club members in cents (>= 0)"
        INTEGER non_member_vehicle_fee_cents "Unit registration fee per vehicle for non-members in cents (>= 0)"
        INTEGER booth_space_fee_cents "Unit fee per vendor booth space in cents (>= 0)"
    }

    tshirt_prices {
        TEXT size PK "T-shirt size: S, M, L, XL, XXL, or XXXL"
        INTEGER unit_price_cents "Unit price for this t-shirt size in cents (>= 0)"
    }

    people {
        INTEGER id PK "Unique person identifier"
        TEXT first_name "Required first name"
        TEXT last_name "Required last name"
        TEXT street_address "Required street address"
        TEXT city "Required city"
        TEXT state "Required state"
        TEXT zip "Required ZIP or postal code"
        TEXT phone "Optional standardized 10-digit phone number (ASCII digits only; phone or email required)"
        TEXT email "Optional email address (NULL when empty; phone or email required)"
        INTEGER is_club_member "Boolean (0 or 1): whether the person is a local club member"
        INTEGER fees_paid_cents "Total fees paid by the person in cents (>= 0, default 0)"
    }

    vehicles {
        INTEGER id PK "Unique vehicle record identifier"
        INTEGER person_id FK "Owning person (references people.id, ON DELETE CASCADE)"
        INTEGER car_number UK "Unique sequential car registration number (>= 1, never reused)"
        INTEGER year "Required 4-digit vehicle year (1000-9999)"
        TEXT make "Required vehicle make"
        TEXT model "Required vehicle model"
        INTEGER is_featured "Boolean (0 or 1): whether the vehicle is a featured vehicle in the show"
    }

    vendor_booths {
        INTEGER id PK "Unique vendor booth record identifier"
        INTEGER person_id FK "Owning person (references people.id, ON DELETE CASCADE)"
        INTEGER quantity "Number of booth spaces purchased (>= 1)"
        TEXT company_name "Optional company name (NULL when empty or whitespace-only)"
        TEXT description "Required description of products for sale or items demonstrated"
    }

    tshirt_orders {
        INTEGER person_id PK,FK "Owning person (references people.id, ON DELETE CASCADE)"
        TEXT size PK,FK "T-shirt size (references tshirt_prices.size, ON DELETE RESTRICT)"
        INTEGER quantity "Number of t-shirts of this size ordered (>= 1)"
    }

    people ||..o{ vehicles : "registers"
    people ||..o{ vendor_booths : "purchases"
    people ||--o{ tshirt_orders : "orders"
    tshirt_prices ||--o{ tshirt_orders : "prices"
```

## SQLite Type and Constraint Conventions

- Define all tables as SQLite `STRICT` tables (`CREATE TABLE ... STRICT`).
  `STRICT` mode enforces column types at the SQLite engine level.
- Store boolean columns (`people.is_club_member` and `vehicles.is_featured`) as
  `INTEGER` with `CHECK (column IN (0, 1))`. Use `0` for false and `1` for
  true. SQLite `STRICT` tables do not allow the `BOOLEAN` type name.
- Store monetary amounts as non-negative `INTEGER` values in cents
  (`CHECK (column >= 0)`). Storing cents as integers avoids floating-point
  rounding errors for dollars and cents.
- Enable `PRAGMA foreign_keys = ON` on every database connection so SQLite
  enforces all foreign key constraints and `ON DELETE` rules.
- When `show-storage` creates a new show database, it sets
  `journal_mode = DELETE` and `synchronous = FULL`. When `show-storage` opens
  an existing database, it sets connection-local `synchronous = FULL` and keeps
  the existing `journal_mode`.
- Trim leading and trailing whitespace from all text inputs before storage.
- Mark every non-optional column as `NOT NULL`. For required text columns,
  reject input that is empty after trimming.
- Store empty or whitespace-only input for optional text columns as `NULL`.

## Schema Versioning and Upgrades

- Track the schema version of the show database with SQLite's built-in
  `PRAGMA user_version`.
- Version `0` indicates an uninitialized show database. Version `1` is the
  initial schema. Version `2` is the current schema defined in this document
  and adds optional show metadata (`show_name`, `start_date`, `end_date`) on
  `show_settings` and makes `people.phone` and `people.email` individually
  nullable while requiring at least one.
- When `show-storage` opens a show database with a supported lower
  `user_version` (`0` or `1`), it disables `PRAGMA foreign_keys` outside the
  transaction so table rebuilds do not cascade-delete child rows. It starts an
  immediate transaction, runs each missing migration in order (`0` to `1` to
  `2`, or `1` to `2`), executes `PRAGMA foreign_key_check`, updates
  `PRAGMA user_version` to the current version, commits, and re-enables
  `PRAGMA foreign_keys = ON`.
- If a show database has a negative `user_version`, `show-storage` rejects it
  as an invalid database.
- If a show database has a `user_version` higher than the application supports,
  `show-storage` refuses to open it and returns an error. This check prevents
  data corruption from an incompatible schema.

## Table Rules and Lifecycle Invariants

### `show_settings`

- `id` is `INTEGER PRIMARY KEY` with `CHECK (id = 1)`, which allows at most one
  row. Database initialization inserts that row.
- `show_name` is optional (`TEXT`, nullable). Store empty or whitespace-only
  input as `NULL`. SQLite enforces
  `CHECK (show_name IS NULL OR length(trim(show_name)) > 0)`.
- `start_date` and `end_date` are optional (`TEXT`, nullable) ISO-8601 dates
  formatted as `YYYY-MM-DD`. SQLite enforces:
  - `length(column) = 10` and `column GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'`
    when not `NULL`.
  - `CHECK ((start_date IS NULL) = (end_date IS NULL))` (both must be `NULL` or
    both must be set).
  - `CHECK (start_date IS NULL OR end_date >= start_date)`.
- `registration-core` also validates that both dates are real Gregorian
  calendar dates with 4-digit years (`1000`–`9999`). `desktop-ui` displays and
  accepts dates as `MM/DD/YYYY` (with a calendar picker popup) and converts
  them to `YYYY-MM-DD` for storage.
- `next_car_number`, `member_vehicle_fee_cents`,
  `non_member_vehicle_fee_cents`, and `booth_space_fee_cents` are `NOT NULL`.
- When `show-storage` initializes a new show database, it sets `show_name`,
  `start_date`, and `end_date` to `NULL`, sets `next_car_number` to `1`, and
  sets `member_vehicle_fee_cents`, `non_member_vehicle_fee_cents`, and
  `booth_space_fee_cents` to `0`.
- Enforce `CHECK (next_car_number >= 1)` and `CHECK (column >= 0)` for each
  fee column.
- `next_car_number` must never decrease (`NEW.next_car_number >= OLD.next_car_number`).
  Trigger `show_settings_next_car_number_non_decreasing` enforces this rule
  (`BEFORE UPDATE OF next_car_number ON show_settings`,
  `WHEN NEW.next_car_number < OLD.next_car_number`,
  `RAISE(ABORT, 'next_car_number must not decrease')`).

### `tshirt_prices`

- When `show-storage` initializes a new show database, it inserts all six
  allowed sizes: `S`, `M`, `L`, `XL`, `XXL`, and `XXXL`. Each row starts with
  `unit_price_cents = 0`.
- `size` is `TEXT PRIMARY KEY NOT NULL`, and `unit_price_cents` is
  `INTEGER NOT NULL`.
- Enforce `CHECK (size IN ('S', 'M', 'L', 'XL', 'XXL', 'XXXL'))` and
  `CHECK (unit_price_cents >= 0)`.
- The organizer can configure each size's unit price independently per show.

### `people`

- One row represents one person in the show.
- The organizer can update a person's registration to add or remove vehicles,
  vendor booths, and t-shirt orders.
- The same person can hold any mix of vehicles, vendor booths, and t-shirt
  orders (for example, both a vehicle and a vendor booth).
- Personal columns (`first_name`, `last_name`, `street_address`, `city`,
  `state`, `zip`) and membership status (`is_club_member`) are `NOT NULL`.
- Each required text column enforces `CHECK (length(trim(column)) > 0)`.
- `phone` and `email` are each nullable (`NULL` when empty or
  whitespace-only), and SQLite enforces
  `CHECK (phone IS NOT NULL OR email IS NOT NULL)`.
- When `phone` is provided, it accepts only ASCII digits, spaces, dashes, dots,
  and parentheses after trimming whitespace. `registration-core` requires
  exactly 10 ASCII digits and stores only those digits (`0`–`9`).
- SQLite enforces
  `CHECK (phone IS NULL OR (length(phone) = 10 AND phone NOT GLOB '*[^0-9]*'))`
  on `phone`.
- SQLite enforces `CHECK (email IS NULL OR length(trim(email)) > 0)` on
  `email`.
- `fees_paid_cents` is `NOT NULL DEFAULT 0` and enforces
  `CHECK (fees_paid_cents >= 0)`.
- Deleting a row from `people` cascades to delete that person's rows in
  `vehicles`, `vendor_booths`, and `tshirt_orders` (`ON DELETE CASCADE`).
- Every person record must own at least one item across `vehicles`,
  `vendor_booths`, and `tshirt_orders`. To create a new person, insert the
  person and at least one item in one transaction. When the organizer removes
  the last item from a person, `registration-core` removes that person record
  in the same transaction.

### `vehicles`

- One person can register zero or more vehicles.
- `person_id` references `people.id` with `ON DELETE CASCADE`.
- `person_id`, `car_number`, `year`, `make`, `model`, and `is_featured` are
  `NOT NULL`.
- `make` and `model` enforce `CHECK (length(trim(column)) > 0)`.
- `year` must be a 4-digit integer (`CHECK (year BETWEEN 1000 AND 9999)`).
- `car_number` is unique across the show (`UNIQUE`, `CHECK (car_number >= 1)`).
  `registration-core` assigns `car_number` from `show_settings.next_car_number`
  starting at `1` and increments `next_car_number` in the same transaction.
- `registration-core` never reuses a car number within a show. Deleting a
  vehicle does not decrement `show_settings.next_car_number`.

### `vendor_booths`

- One person can have zero or more vendor booth records.
- `person_id` references `people.id` with `ON DELETE CASCADE`.
- `person_id`, `quantity`, and `description` are `NOT NULL`.
- `quantity` is the number of booth spaces purchased for that record. Enforce
  `CHECK (quantity >= 1)`.
- `description` describes the products for sale or items demonstrated and
  enforces `CHECK (length(trim(description)) > 0)`.
- `company_name` is optional. Store empty or whitespace-only input as `NULL`.
  SQLite enforces
  `CHECK (company_name IS NULL OR length(trim(company_name)) > 0)`.

### `tshirt_orders`

- One person can have zero or more t-shirt order lines.
- The composite primary key `(person_id, size)` allows at most one line per
  t-shirt size for each person.
- `person_id`, `size`, and `quantity` are `NOT NULL`.
- `person_id` references `people.id` with `ON DELETE CASCADE`.
- `size` references `tshirt_prices.size` with `ON DELETE RESTRICT`.
- Enforce `CHECK (quantity >= 1)`.

## Dynamic Fee Calculation (`fees_due_cents`)

The database does not store `fees_due_cents` as a column. `registration-core`
calculates `fees_due_cents` dynamically for a person from that person's
current items, `is_club_member`, and the show's current unit prices:

- **Vehicles:** When `is_club_member` is true (`1`), multiply the person's
  vehicle count by `show_settings.member_vehicle_fee_cents`. When
  `is_club_member` is false (`0`), multiply the vehicle count by
  `show_settings.non_member_vehicle_fee_cents`. Setting
  `member_vehicle_fee_cents` to `0` makes member vehicle registration free.
- **Vendor booths:** Multiply the sum of `vendor_booths.quantity` for the
  person by `show_settings.booth_space_fee_cents`. Use `0` when the person has
  no vendor booth rows (for example, `COALESCE(SUM(quantity), 0)`).
- **T-shirts:** Sum `tshirt_orders.quantity * tshirt_prices.unit_price_cents`
  across all t-shirt order lines for the person. Use `0` when the person has
  no t-shirt order rows.
- **Total:** `fees_due_cents` is the sum of the vehicle, vendor booth, and
  t-shirt totals.

When the organizer changes a show price, the calculated `fees_due_cents`
updates immediately. `fees_paid_cents` tracks the total amount paid by the
person without individual payment records.

`registration-core` allows overpayment. `fees_paid_cents` may exceed
`fees_due_cents`, for example after a show price decreases. A positive
`fees_paid_cents - fees_due_cents` balance indicates that the person is due a
refund.
