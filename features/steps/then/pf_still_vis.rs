use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the person dialog shall remain visible")]
fn pf_still_vis(app: &AppWorld) {
    assert!(app.window().get_person_dialog_visible());
}
