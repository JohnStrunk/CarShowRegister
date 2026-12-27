use rstest_bdd_macros::then;
use rusqlite::Connection;

use crate::steps::app_world::AppWorld;

#[then("all six STRICT tables and default rows shall exist")]
fn strict_tables_exist(app: &mut AppWorld) {
    let path = if let Some(db) = app.active_db.as_ref() {
        db.path().to_path_buf()
    } else if let Some(Ok(db)) = app.open_result.as_ref() {
        db.path().to_path_buf()
    } else {
        panic!("expected an open database");
    };

    let conn = Connection::open(&path).expect("open db to inspect schema");
    let expected_tables = [
        "show_settings",
        "tshirt_prices",
        "people",
        "vehicles",
        "vendor_booths",
        "tshirt_orders",
    ];
    for table in expected_tables {
        let sql: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1;",
                [table],
                |row| row.get(0),
            )
            .unwrap_or_else(|_| panic!("table {table} must exist"));
        assert!(
            sql.to_uppercase().contains("STRICT"),
            "table {table} must be STRICT: {sql}"
        );
    }

    let trigger_exists: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master
             WHERE type = 'trigger' AND name = 'show_settings_next_car_number_non_decreasing';",
            [],
            |row| row.get(0),
        )
        .expect("check trigger");
    assert_eq!(trigger_exists, 1);

    let settings: (i64, i64, i64, i64, i64) = conn
        .query_row(
            "SELECT id, next_car_number, member_vehicle_fee_cents,
                    non_member_vehicle_fee_cents, booth_space_fee_cents
             FROM show_settings;",
            [],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .expect("show_settings singleton row must exist");
    assert_eq!(settings, (1, 1, 0, 0, 0));

    let mut stmt = conn
        .prepare("SELECT size, unit_price_cents FROM tshirt_prices ORDER BY rowid;")
        .expect("prepare tshirt_prices");
    let rows: Vec<(String, i64)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query tshirt_prices")
        .collect::<Result<Vec<_>, _>>()
        .expect("collect tshirt_prices");
    assert_eq!(
        rows,
        vec![
            ("S".to_string(), 0),
            ("M".to_string(), 0),
            ("L".to_string(), 0),
            ("XL".to_string(), 0),
            ("XXL".to_string(), 0),
            ("XXXL".to_string(), 0),
        ]
    );
}
