use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

const ROW_HEIGHT_PX: f32 = 34.0;

#[then("the \"{table}\" table shall require vertical scrolling")]
fn view_vscroll_needed(app: &AppWorld, table: String) {
    let window = app.window();
    let list_label = format!("{table} rows");
    let list_el = ElementHandle::find_by_accessible_label(window, &list_label)
        .next()
        .unwrap_or_else(|| panic!("missing '{list_label}' list element"));
    let visible_height = list_el.size().height;
    let row_count = match table.as_str() {
        "Owners" => window.get_owners_rows().row_count(),
        "Vehicles" => window.get_vehicles_rows().row_count(),
        "Vendors" => window.get_vendors_rows().row_count(),
        "T-Shirts" => window.get_tshirts_rows().row_count(),
        other => panic!("unknown view table '{other}'"),
    };
    let content_height = row_count as f32 * ROW_HEIGHT_PX;
    assert!(
        content_height > visible_height,
        "expected vertical scrolling on '{table}' (content_height={content_height}, visible_height={visible_height})"
    );
}
