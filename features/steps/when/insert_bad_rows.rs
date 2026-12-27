use rstest_bdd_macros::when;
use rusqlite::Connection;

use crate::steps::app_world::AppWorld;

#[when("invalid rows violating SQLite constraints are inserted directly")]
fn insert_bad_rows(app: &mut AppWorld) {
    let db_path = app
        .created_db_path
        .clone()
        .expect("created_db_path must be set");
    let conn = Connection::open(&db_path).expect("open raw sqlite connection");
    conn.pragma_update(None, "foreign_keys", true)
        .expect("enable foreign_keys");

    conn.execute(
        "INSERT INTO people (
            first_name, last_name, street_address, city, state, zip, phone, email, is_club_member
         ) VALUES ('Ada', 'Lovelace', '1 Way', 'City', 'ST', '12345', '5551234567', 'a@b.com', 0);",
        [],
    )
    .expect("seed valid person");

    let cases: &[(&str, &str)] = &[
        (
            "second settings row",
            "INSERT INTO show_settings VALUES (2, 1, 0, 0, 0);",
        ),
        (
            "negative member fee",
            "UPDATE show_settings SET member_vehicle_fee_cents = -1 WHERE id = 1;",
        ),
        (
            "decreasing next_car_number",
            "UPDATE show_settings SET next_car_number = 5 WHERE id = 1; UPDATE show_settings SET next_car_number = 4 WHERE id = 1;",
        ),
        (
            "invalid tshirt size",
            "INSERT INTO tshirt_prices VALUES ('XS', 100);",
        ),
        (
            "negative tshirt price",
            "UPDATE tshirt_prices SET unit_price_cents = -5 WHERE size = 'M';",
        ),
        (
            "null person phone",
            "INSERT INTO people (first_name, last_name, street_address, city, state, zip, phone, email, is_club_member) VALUES ('A','B','C','D','E','1',NULL,'a@b',0);",
        ),
        (
            "bad boolean club member",
            "INSERT INTO people (first_name, last_name, street_address, city, state, zip, phone, email, is_club_member) VALUES ('A','B','C','D','E','1','5551234567','a@b',2);",
        ),
        (
            "text in strict integer",
            "UPDATE people SET fees_paid_cents = 'oops' WHERE id = 1;",
        ),
        (
            "bad phone digits",
            "INSERT INTO people (first_name, last_name, street_address, city, state, zip, phone, email, is_club_member) VALUES ('A','B','C','D','E','1','555-123-45','a@b',0);",
        ),
        (
            "bad vehicle year",
            "INSERT INTO vehicles (person_id, car_number, year, make, model, is_featured) VALUES (1, 1, 99, 'Ford', 'T', 0);",
        ),
        (
            "bad vehicle boolean",
            "INSERT INTO vehicles (person_id, car_number, year, make, model, is_featured) VALUES (1, 1, 1967, 'Ford', 'T', 3);",
        ),
        (
            "zero booth qty",
            "INSERT INTO vendor_booths (person_id, quantity, description) VALUES (1, 0, 'Parts');",
        ),
        (
            "blank booth desc",
            "INSERT INTO vendor_booths (person_id, quantity, description) VALUES (1, 1, '   ');",
        ),
        (
            "zero shirt qty",
            "INSERT INTO tshirt_orders (person_id, size, quantity) VALUES (1, 'M', 0);",
        ),
        (
            "orphan vehicle fk",
            "INSERT INTO vehicles (person_id, car_number, year, make, model, is_featured) VALUES (999, 10, 1967, 'Ford', 'T', 0);",
        ),
        (
            "delete referenced shirt price",
            "INSERT INTO tshirt_orders (person_id, size, quantity) VALUES (1, 'S', 1); DELETE FROM tshirt_prices WHERE size = 'S';",
        ),
    ];

    app.prop_failures.clear();
    app.check_count = 0;
    for (name, sql) in cases {
        app.check_count += 1;
        let res = if *name == "decreasing next_car_number" {
            conn.execute_batch("UPDATE show_settings SET next_car_number = 5 WHERE id = 1;")
                .expect("bump next_car_number");
            conn.execute_batch("UPDATE show_settings SET next_car_number = 4 WHERE id = 1;")
        } else if *name == "delete referenced shirt price" {
            conn.execute(
                "INSERT INTO tshirt_orders (person_id, size, quantity) VALUES (1, 'S', 1);",
                [],
            )
            .expect("seed shirt order");
            conn.execute_batch("DELETE FROM tshirt_prices WHERE size = 'S';")
        } else {
            conn.execute_batch(sql)
        };
        if res.is_ok() {
            app.prop_failures
                .push(format!("constraint '{name}' unexpectedly succeeded"));
        }
    }
}
