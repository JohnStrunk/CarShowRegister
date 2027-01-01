use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the error modal is shown with message \"{msg}\"")]
fn err_modal_short(app: &mut AppWorld, msg: String) {
    let window = app.window();
    window.set_error_modal_title("Error".into());
    window.set_error_modal_message(msg.into());
    window.set_error_modal_visible(true);
}
