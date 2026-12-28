use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the person dialog Save and Reset buttons shall be enabled")]
fn pf_btns_enabled(app: &AppWorld) {
    assert!(app.window().get_person_dialog_dirty());
}
