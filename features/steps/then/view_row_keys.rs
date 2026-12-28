use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" table row keys shall be \"{expected}\"")]
fn view_row_keys(app: &AppWorld, table: String, expected: String) {
    let window = app.window();
    let actual: Vec<String> = match table.as_str() {
        "Owners" => window
            .get_owners_rows()
            .iter()
            .map(|r| r.id.to_string())
            .collect(),
        "Vehicles" => window
            .get_vehicles_rows()
            .iter()
            .map(|r| r.id.to_string())
            .collect(),
        "Vendors" => window
            .get_vendors_rows()
            .iter()
            .map(|r| r.id.to_string())
            .collect(),
        "T-Shirts" => window
            .get_tshirts_rows()
            .iter()
            .map(|r| r.id.to_string())
            .collect(),
        other => panic!("unknown view table '{other}'"),
    };
    let expected_vec: Vec<&str> = expected.split(',').map(str::trim).collect();
    assert_eq!(actual, expected_vec, "row keys mismatch on '{table}'");
}
