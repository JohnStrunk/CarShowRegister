use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks Cancel in the person dialog")]
fn pf_click_cancel(app: &mut AppWorld) {
    app.window().invoke_person_cancel_clicked();
}
