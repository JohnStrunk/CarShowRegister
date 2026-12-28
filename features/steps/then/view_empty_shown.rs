use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;
use slint::ComponentHandle;

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" table shall show \"{message}\" centered in the empty body")]
fn view_empty_shown(app: &AppWorld, table: String, message: String) {
    let window = app.window();
    let el = ElementHandle::find_by_accessible_label(window, &message)
        .next()
        .unwrap_or_else(|| panic!("missing empty-state message '{message}' on '{table}'"));
    let expected_prop = match table.as_str() {
        "Owners" => window.get_owners_empty_message(),
        "Vehicles" => window.get_vehicles_empty_message(),
        "Vendors" => window.get_vendors_empty_message(),
        "T-Shirts" => window.get_tshirts_empty_message(),
        other => panic!("unknown view table '{other}'"),
    };
    assert_eq!(expected_prop.as_str(), message);
    let first_header = if table == "Vehicles" {
        "Car Number"
    } else {
        "Name"
    };
    let header = ElementHandle::find_by_accessible_label(window, first_header)
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .unwrap_or_else(|| panic!("missing '{first_header}' header on '{table}'"));
    assert!(
        el.absolute_position().y > header.absolute_position().y,
        "expected empty-state message below column headers on '{table}'"
    );
    let msg_center_x = el.absolute_position().x + el.size().width / 2.0;
    let window_center_x = window.window().size().width as f32 / 2.0;
    assert!(
        (msg_center_x - window_center_x).abs() <= 40.0,
        "expected empty-state message horizontally centered on '{table}'"
    );
}
