use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;

use car_show_register::view_tables::{
    OwnersSortColumn, TShirtsSortColumn, VehiclesSortColumn, VendorsSortColumn,
};

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" table shall have filter icons on columns \"{expected}\"")]
fn flt_icons_on(app: &AppWorld, table: String, expected: String) {
    let window = app.window();
    let expected_cols: Vec<&str> = if expected == "none" {
        Vec::new()
    } else {
        expected
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect()
    };
    let all_cols: Vec<&str> = match table.as_str() {
        "People" => vec![
            "Name", "Member", "Cars", "Booths", "Shirts", "Owed", "Paid", "Due",
        ],
        "Owners" => OwnersSortColumn::ALL.iter().map(|c| c.label()).collect(),
        "Vehicles" => VehiclesSortColumn::ALL.iter().map(|c| c.label()).collect(),
        "Vendors" => VendorsSortColumn::ALL.iter().map(|c| c.label()).collect(),
        "Shirts" => TShirtsSortColumn::ALL.iter().map(|c| c.label()).collect(),
        other => panic!("unknown table '{other}'"),
    };
    for col in all_cols {
        let label = format!("Filter {col}");
        let found = ElementHandle::find_by_accessible_label(window, &label)
            .any(|h| h.accessible_role() == Some(AccessibleRole::Button));
        let should_exist = expected_cols.contains(&col);
        assert_eq!(
            found, should_exist,
            "filter icon presence mismatch on '{table}' column '{col}': expected {should_exist}, got {found}"
        );
    }
}
