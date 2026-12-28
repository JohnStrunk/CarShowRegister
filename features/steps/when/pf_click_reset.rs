use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks Reset in the person dialog")]
fn pf_click_reset(app: &mut AppWorld) {
    app.window().invoke_person_reset_clicked();
}
