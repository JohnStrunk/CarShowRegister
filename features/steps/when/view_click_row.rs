use rstest_bdd_macros::when;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks \"{table}\" row {row_idx:usize}")]
fn view_click_row(app: &mut AppWorld, table: String, row_idx: usize) {
    let window = app.window();
    match table.as_str() {
        "Owners" => {
            let row = window
                .get_owners_rows()
                .row_data(row_idx)
                .unwrap_or_else(|| panic!("missing Owners row {row_idx}"));
            window.invoke_owners_row_clicked(row.person_id);
        }
        "Vehicles" => {
            let row = window
                .get_vehicles_rows()
                .row_data(row_idx)
                .unwrap_or_else(|| panic!("missing Vehicles row {row_idx}"));
            window.invoke_vehicles_row_clicked(row.person_id);
        }
        "Vendors" => {
            let row = window
                .get_vendors_rows()
                .row_data(row_idx)
                .unwrap_or_else(|| panic!("missing Vendors row {row_idx}"));
            window.invoke_vendors_row_clicked(row.person_id);
        }
        "T-Shirts" => {
            let row = window
                .get_tshirts_rows()
                .row_data(row_idx)
                .unwrap_or_else(|| panic!("missing T-Shirts row {row_idx}"));
            window.invoke_tshirts_row_clicked(row.person_id);
        }
        other => panic!("unknown view table '{other}'"),
    }
}
