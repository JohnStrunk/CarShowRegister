use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the in-window error modal shall be visible naming \"{field}\" and the expected format")]
fn err_modal_one_field(app: &AppWorld, field: String) {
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
        msg.contains(&field),
        "expected error modal message to name '{field}', got: {msg}"
    );
    assert!(
        msg.contains("2 decimal places") || msg.contains("two decimal places"),
        "expected error modal message to describe expected format, got: {msg}"
    );
}
