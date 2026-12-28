use rstest_bdd_macros::given;
use rusqlite::Connection;

use crate::steps::app_world::AppWorld;

#[given("a version 1 SQLite show database with existing registration data exists")]
fn v1_sqlite_seeded(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("v1-existing.sqlite");
    {
        let conn = Connection::open(&db_path).expect("seed v1 sqlite file");
        conn.execute_batch(
            "PRAGMA journal_mode = DELETE;
             PRAGMA foreign_keys = ON;
             CREATE TABLE show_settings (
                 id INTEGER PRIMARY KEY CHECK (id = 1),
                 next_car_number INTEGER NOT NULL CHECK (next_car_number >= 1),
                 member_vehicle_fee_cents INTEGER NOT NULL CHECK (member_vehicle_fee_cents >= 0),
                 non_member_vehicle_fee_cents INTEGER NOT NULL CHECK (non_member_vehicle_fee_cents >= 0),
                 booth_space_fee_cents INTEGER NOT NULL CHECK (booth_space_fee_cents >= 0)
             ) STRICT;
             INSERT INTO show_settings VALUES (1, 5, 1500, 2500, 5000);
             CREATE TABLE tshirt_prices (
                 size TEXT PRIMARY KEY NOT NULL CHECK (size IN ('S', 'M', 'L', 'XL', 'XXL', 'XXXL')),
                 unit_price_cents INTEGER NOT NULL CHECK (unit_price_cents >= 0)
             ) STRICT;
             INSERT INTO tshirt_prices VALUES
                 ('S', 1000), ('M', 1200), ('L', 1400),
                 ('XL', 1600), ('XXL', 1800), ('XXXL', 2000);
             CREATE TABLE people (
                 id INTEGER PRIMARY KEY,
                 first_name TEXT NOT NULL CHECK (length(trim(first_name)) > 0),
                 last_name TEXT NOT NULL CHECK (length(trim(last_name)) > 0),
                 street_address TEXT NOT NULL CHECK (length(trim(street_address)) > 0),
                 city TEXT NOT NULL CHECK (length(trim(city)) > 0),
                 state TEXT NOT NULL CHECK (length(trim(state)) > 0),
                 zip TEXT NOT NULL CHECK (length(trim(zip)) > 0),
                 phone TEXT NOT NULL CHECK (length(phone) = 10 AND phone NOT GLOB '*[^0-9]*'),
                 email TEXT NOT NULL CHECK (length(trim(email)) > 0),
                 is_club_member INTEGER NOT NULL CHECK (is_club_member IN (0, 1)),
                 fees_paid_cents INTEGER NOT NULL DEFAULT 0 CHECK (fees_paid_cents >= 0)
             ) STRICT;
             CREATE TABLE vehicles (
                 id INTEGER PRIMARY KEY,
                 person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
                 car_number INTEGER NOT NULL UNIQUE CHECK (car_number >= 1),
                 year INTEGER NOT NULL CHECK (year BETWEEN 1000 AND 9999),
                 make TEXT NOT NULL CHECK (length(trim(make)) > 0),
                 model TEXT NOT NULL CHECK (length(trim(model)) > 0),
                 is_featured INTEGER NOT NULL CHECK (is_featured IN (0, 1))
             ) STRICT;
             CREATE TABLE vendor_booths (
                 id INTEGER PRIMARY KEY,
                 person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
                 quantity INTEGER NOT NULL CHECK (quantity >= 1),
                 company_name TEXT CHECK (company_name IS NULL OR length(trim(company_name)) > 0),
                 description TEXT NOT NULL CHECK (length(trim(description)) > 0)
             ) STRICT;
             CREATE TABLE tshirt_orders (
                 person_id INTEGER NOT NULL REFERENCES people(id) ON DELETE CASCADE,
                 size TEXT NOT NULL REFERENCES tshirt_prices(size) ON DELETE RESTRICT,
                 quantity INTEGER NOT NULL CHECK (quantity >= 1),
                 PRIMARY KEY (person_id, size)
             ) STRICT;
             INSERT INTO people VALUES (
                 1, 'Ada', 'Lovelace', '1 Main St', 'Austin', 'TX', '78701',
                 '5125550101', 'ada@example.com', 1, 2500
             );
             INSERT INTO vehicles VALUES (1, 1, 4, 1967, 'Ford', 'Mustang', 1);
             INSERT INTO vendor_booths VALUES (1, 1, 2, 'Parts Co', 'Vintage parts');
             INSERT INTO tshirt_orders VALUES (1, 'M', 2);
             PRAGMA user_version = 1;",
        )
        .expect("populate v1 database");
    }
    app.existing_file = Some(db_path);
}
