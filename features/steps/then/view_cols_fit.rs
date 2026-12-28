use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;
use slint::ComponentHandle;

use car_show_register::view_tables::{
    OwnersSortColumn, TShirtsSortColumn, VehiclesSortColumn, VendorsSortColumn,
};

use crate::steps::app_world::AppWorld;

#[then("all \"{table}\" table columns shall fit within the window without a horizontal scrollbar")]
fn view_cols_fit(app: &AppWorld, table: String) {
    let window = app.window();
    let win_width = window.window().size().width as f32;
    let labels: Vec<&'static str> = match table.as_str() {
        "Owners" => OwnersSortColumn::ALL.iter().map(|c| c.label()).collect(),
        "Vehicles" => VehiclesSortColumn::ALL.iter().map(|c| c.label()).collect(),
        "Vendors" => VendorsSortColumn::ALL.iter().map(|c| c.label()).collect(),
        "T-Shirts" => TShirtsSortColumn::ALL.iter().map(|c| c.label()).collect(),
        other => panic!("unknown view table '{other}'"),
    };
    let mut prev_right = f32::NEG_INFINITY;
    for label in labels {
        let el = ElementHandle::find_by_accessible_label(window, label)
            .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("missing '{table}' table header '{label}'"));
        let pos = el.absolute_position();
        let width = el.size().width;
        let right = pos.x + width;
        assert!(width > 0.0, "column '{label}' in '{table}' has zero width");
        assert!(
            pos.x >= prev_right - 0.5,
            "column '{label}' in '{table}' overlaps previous column (x={}, prev_right={prev_right})",
            pos.x
        );
        assert!(
            right <= win_width + 0.5,
            "column '{label}' in '{table}' extends past window width (right={right}, win_width={win_width})"
        );
        prev_right = right;
    }
    let list_label = format!("{table} rows");
    if let Some(list_el) = ElementHandle::find_by_accessible_label(window, &list_label).next() {
        let list_right = list_el.absolute_position().x + list_el.size().width;
        assert!(
            list_right <= win_width + 0.5,
            "'{list_label}' extends past window width (right={list_right}, win_width={win_width})"
        );
    }
}
