use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks the \"Print...\" button")]
fn click_print_btn(app: &mut AppWorld) {
    let window = app.window();
    let handle = ElementHandle::find_by_accessible_label(window, "Print...")
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .expect("expected 'Print...' button");
    handle.invoke_accessible_default_action();
}
