use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer confirms deleting the person")]
fn pf_confirm_del(app: &mut AppWorld) {
    app.window().invoke_person_delete_confirm_delete();
}
