use car_show_register::view_tables::{
    OwnersSortColumn, TShirtsSortColumn, VehiclesSortColumn, VendorsSortColumn,
};

/// Returns the Slint table index for a secondary tab name (`Owners` = 0 .. `Shirts` = 3).
pub fn table_tab_index(table: &str) -> i32 {
    match table {
        "Owners" => 0,
        "Vehicles" => 1,
        "Vendors" => 2,
        "Shirts" => 3,
        other => panic!("unknown secondary view table '{other}'"),
    }
}

/// Returns the column index for a secondary tab column label.
pub fn table_column_index(table: &str, column: &str) -> i32 {
    match table {
        "Owners" => OwnersSortColumn::ALL
            .into_iter()
            .find(|c| c.label() == column)
            .map(OwnersSortColumn::index)
            .unwrap_or_else(|| panic!("unknown Owners column '{column}'")),
        "Vehicles" => VehiclesSortColumn::ALL
            .into_iter()
            .find(|c| c.label() == column)
            .map(VehiclesSortColumn::index)
            .unwrap_or_else(|| panic!("unknown Vehicles column '{column}'")),
        "Vendors" => VendorsSortColumn::ALL
            .into_iter()
            .find(|c| c.label() == column)
            .map(VendorsSortColumn::index)
            .unwrap_or_else(|| panic!("unknown Vendors column '{column}'")),
        "Shirts" => TShirtsSortColumn::ALL
            .into_iter()
            .find(|c| c.label() == column)
            .map(TShirtsSortColumn::index)
            .unwrap_or_else(|| panic!("unknown Shirts column '{column}'")),
        other => panic!("unknown secondary view table '{other}'"),
    }
}
