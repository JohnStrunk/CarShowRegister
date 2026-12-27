use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"Open...\" and cancels the dialog")]
fn open_cancels_dialog(app: &mut AppWorld) {
    *app.dialogs.next_open.borrow_mut() = None;
    app.window().invoke_open_clicked();
}
