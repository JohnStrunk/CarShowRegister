use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("a non-empty tooltip shall be visible")]
fn tooltip_is_visible(app: &AppWorld) {
    let window = app.window();
    let label = app
        .last_hovered_label
        .as_deref()
        .expect("pointer must hover a button before checking tooltip");
    let expected = match label {
        "Open..." => window.get_open_button_tooltip().to_string(),
        "New..." => window.get_new_button_tooltip().to_string(),
        "Exit" => window.get_exit_button_tooltip().to_string(),
        "Close Database" => window.get_close_button_tooltip().to_string(),
        "Configuration" => window.get_config_tab_tooltip().to_string(),
        "People" => window.get_people_tab_tooltip().to_string(),
        "Add Person..." => window.get_add_person_button_tooltip().to_string(),
        "Name" => "Sort by person name (Last, First).".to_string(),
        "Member" => "Sort by club membership status.".to_string(),
        "Cars" => "Sort by total registered vehicles.".to_string(),
        "Booths" => "Sort by total vendor booth spaces.".to_string(),
        "T-Shirts" => "Sort by total t-shirts ordered.".to_string(),
        "Owed" => "Sort by total fees owed.".to_string(),
        "Paid" => "Sort by total fees paid.".to_string(),
        "Due" => "Sort by remaining balance due.".to_string(),
        "Save" => window.get_save_button_tooltip().to_string(),
        "Reset" => window.get_reset_button_tooltip().to_string(),
        "Reports" => window.get_reports_tab_tooltip().to_string(),
        "Registered Owners" => window.get_report_owners_tooltip().to_string(),
        "Registered Vehicles" => window.get_report_vehicles_tooltip().to_string(),
        "Registered Vendors" => window.get_report_vendors_tooltip().to_string(),
        "T-Shirts Ordered" => window.get_report_tshirts_tooltip().to_string(),
        other => panic!("unexpected hovered button label '{other}'"),
    };
    assert!(
        window.get_tooltip_visible(),
        "expected tooltip to be visible while hovering over '{label}'"
    );
    let actual = window.get_active_tooltip().to_string();
    assert_eq!(
        actual, expected,
        "expected tooltip '{expected}' for '{label}', got '{actual}'"
    );
    assert!(
        !actual.trim().is_empty(),
        "expected non-empty tooltip text while hovering over '{label}'"
    );
    let button_el = ElementHandle::find_by_accessible_label(window, label)
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .or_else(|| ElementHandle::find_by_accessible_label(window, label).next())
        .unwrap_or_else(|| panic!("expected hovered button '{label}'"));
    let tooltip_el = ElementHandle::find_by_accessible_label(window, "Active tooltip")
        .next()
        .expect("expected floating tooltip element while hovering");
    let dy = (tooltip_el.absolute_position().y - button_el.absolute_position().y).abs();
    assert!(
        dy <= 80.0,
        "expected floating tooltip near button '{label}' (dy={dy}px)"
    );
}
