use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks the \"{label}\" control on the About tab")]
fn about_click_ctl(app: &mut AppWorld, label: String) {
    let window = app.window();
    let handle = ElementHandle::find_by_accessible_label(window, &label)
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .unwrap_or_else(|| panic!("expected button with accessible label '{label}'"));
    handle.invoke_accessible_default_action();
}
