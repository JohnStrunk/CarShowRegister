use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer dismisses the error modal")]
fn err_modal_dismiss(app: &mut AppWorld) {
    app.window().invoke_error_modal_dismissed();
}
