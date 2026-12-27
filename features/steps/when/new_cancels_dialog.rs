use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"New...\" and cancels the dialog")]
fn new_cancels_dialog(app: &mut AppWorld) {
    *app.dialogs.next_save.borrow_mut() = None;
    app.window().invoke_new_clicked();
}
