use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer closes the license modal")]
fn license_close(app: &mut AppWorld) {
    let window = app.window();
    let handle = ElementHandle::find_by_accessible_label(window, "Close")
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .expect("expected 'Close' button in license modal");
    handle.invoke_accessible_default_action();
}
