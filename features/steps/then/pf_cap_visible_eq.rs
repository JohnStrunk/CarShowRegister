use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

fn visible_input_value(window: &car_show_register::app::AppWindow, label: &str) -> String {
    let el = ElementHandle::find_by_accessible_label(window, label)
        .find(|h| h.accessible_role() == Some(AccessibleRole::TextInput))
        .unwrap_or_else(|| panic!("missing text input '{label}'"));
    el.accessible_value().unwrap_or_default().to_string()
}

#[then("visible vehicle and booth inputs shall show capitalized text")]
fn pf_cap_visible_eq(app: &AppWorld) {
    let window = app.window();
    assert_eq!(
        visible_input_value(window, "Vehicle Make"),
        "Chevy",
        "Vehicle Make visible text input did not auto-capitalize"
    );
    assert_eq!(
        visible_input_value(window, "Vehicle Model"),
        "Bel-Air",
        "Vehicle Model visible text input did not auto-capitalize"
    );
    assert_eq!(
        visible_input_value(window, "Company Name"),
        "Acme Auto-Parts",
        "Company Name visible text input did not auto-capitalize"
    );
}
