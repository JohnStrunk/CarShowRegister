use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the delete confirmation modal shall be hidden")]
fn pf_del_hidden(app: &AppWorld) {
    assert!(!app.window().get_person_delete_confirm_visible());
}
