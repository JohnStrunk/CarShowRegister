use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"Exit\"")]
fn exit_selected(app: &mut AppWorld) {
    app.window().invoke_exit_clicked();
}
