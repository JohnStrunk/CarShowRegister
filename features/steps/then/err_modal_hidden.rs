use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the in-window error modal shall not be visible")]
fn err_modal_hidden(app: &AppWorld) {
    assert!(
        !app.window().get_error_modal_visible(),
        "expected in-window error modal to be hidden"
    );
}
