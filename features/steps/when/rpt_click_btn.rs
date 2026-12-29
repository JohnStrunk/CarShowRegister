use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks the \"{label}\" report button")]
fn rpt_click_btn(app: &mut AppWorld, label: String) {
    let window = app.window();
    let handle = ElementHandle::find_by_accessible_label(window, &label)
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .unwrap_or_else(|| panic!("expected report button '{label}'"));
    handle.invoke_accessible_default_action();
}
