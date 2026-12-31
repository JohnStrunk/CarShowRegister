use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks the \"Export as CSV...\" button")]
fn click_csv_exp(app: &mut AppWorld) {
    let window = app.window();
    let handle = ElementHandle::find_by_accessible_label(window, "Export as CSV...")
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .expect("expected 'Export as CSV...' button");
    handle.invoke_accessible_default_action();
}
