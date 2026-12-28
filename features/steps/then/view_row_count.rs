use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" table shall display {expected:usize} rows")]
fn view_row_count(app: &AppWorld, table: String, expected: usize) {
    let window = app.window();
    let actual = match table.as_str() {
        "Owners" => window.get_owners_rows().row_count(),
        "Vehicles" => window.get_vehicles_rows().row_count(),
        "Vendors" => window.get_vendors_rows().row_count(),
        "T-Shirts" => window.get_tshirts_rows().row_count(),
        other => panic!("unknown view table '{other}'"),
    };
    assert_eq!(
        actual, expected,
        "expected {expected} rows in '{table}' table"
    );
}
