use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the license modal shall not be visible")]
fn license_modal_hid(app: &AppWorld) {
    assert!(
        !app.window().get_license_modal_visible(),
        "expected license modal to be hidden"
    );
}
