use rstest_bdd_macros::then;

use car_show_register::view_tables::{
    OwnersSortColumn, TShirtsSortColumn, VehiclesSortColumn, VendorsSortColumn,
};

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" sort indicator shall be column \"{column}\" {direction}")]
fn view_sort_ind(app: &AppWorld, table: String, column: String, direction: String) {
    let window = app.window();
    let expected_asc = match direction.as_str() {
        "ascending" => true,
        "descending" => false,
        other => panic!("unexpected sort direction '{other}'"),
    };
    let (expected_idx, actual_idx, actual_asc) = match table.as_str() {
        "Owners" => {
            let col = OwnersSortColumn::ALL
                .into_iter()
                .find(|c| c.label() == column)
                .unwrap_or_else(|| panic!("unknown Owners column '{column}'"));
            (
                col.index(),
                window.get_owners_sort_column(),
                window.get_owners_sort_ascending(),
            )
        }
        "Vehicles" => {
            let col = VehiclesSortColumn::ALL
                .into_iter()
                .find(|c| c.label() == column)
                .unwrap_or_else(|| panic!("unknown Vehicles column '{column}'"));
            (
                col.index(),
                window.get_vehicles_sort_column(),
                window.get_vehicles_sort_ascending(),
            )
        }
        "Vendors" => {
            let col = VendorsSortColumn::ALL
                .into_iter()
                .find(|c| c.label() == column)
                .unwrap_or_else(|| panic!("unknown Vendors column '{column}'"));
            (
                col.index(),
                window.get_vendors_sort_column(),
                window.get_vendors_sort_ascending(),
            )
        }
        "T-Shirts" => {
            let col = TShirtsSortColumn::ALL
                .into_iter()
                .find(|c| c.label() == column)
                .unwrap_or_else(|| panic!("unknown T-Shirts column '{column}'"));
            (
                col.index(),
                window.get_tshirts_sort_column(),
                window.get_tshirts_sort_ascending(),
            )
        }
        other => panic!("unknown view table '{other}'"),
    };
    assert_eq!(
        actual_idx, expected_idx,
        "sort column mismatch on '{table}'"
    );
    assert_eq!(
        actual_asc, expected_asc,
        "sort direction mismatch on '{table}'"
    );
}
