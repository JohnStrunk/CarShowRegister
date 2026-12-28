use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the in-window error modal shall be visible with a non-empty message")]
fn err_modal_nonempty(app: &AppWorld) {
    let window = app.window();
    assert!(
        window.get_error_modal_visible(),
        "expected in-window error modal to be visible"
    );
    assert!(
        ElementHandle::find_by_accessible_label(window, "OK")
            .next()
            .is_some(),
        "expected rendered 'OK' button in error modal"
    );
    let msg = window.get_error_modal_message().to_string();
    assert!(
        !msg.trim().is_empty(),
        "expected non-empty error modal message"
    );
}
