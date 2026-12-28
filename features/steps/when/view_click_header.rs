use rstest_bdd_macros::when;

use car_show_register::view_tables::{
    OwnersSortColumn, TShirtsSortColumn, VehiclesSortColumn, VendorsSortColumn,
};

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks the \"{table}\" column header \"{column}\"")]
fn view_click_header(app: &mut AppWorld, table: String, column: String) {
    let window = app.window();
    match table.as_str() {
        "Owners" => {
            let col = OwnersSortColumn::ALL
                .into_iter()
                .find(|c| c.label() == column)
                .unwrap_or_else(|| panic!("unknown Owners column '{column}'"));
            window.invoke_owners_header_clicked(col.index());
        }
        "Vehicles" => {
            let col = VehiclesSortColumn::ALL
                .into_iter()
                .find(|c| c.label() == column)
                .unwrap_or_else(|| panic!("unknown Vehicles column '{column}'"));
            window.invoke_vehicles_header_clicked(col.index());
        }
        "Vendors" => {
            let col = VendorsSortColumn::ALL
                .into_iter()
                .find(|c| c.label() == column)
                .unwrap_or_else(|| panic!("unknown Vendors column '{column}'"));
            window.invoke_vendors_header_clicked(col.index());
        }
        "T-Shirts" => {
            let col = TShirtsSortColumn::ALL
                .into_iter()
                .find(|c| c.label() == column)
                .unwrap_or_else(|| panic!("unknown T-Shirts column '{column}'"));
            window.invoke_tshirts_header_clicked(col.index());
        }
        other => panic!("unknown view table '{other}'"),
    }
}
