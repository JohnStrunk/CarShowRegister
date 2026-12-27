use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("no error alert shall have been displayed")]
fn no_error_alert(app: &AppWorld) {
    let errors = app.dialogs.errors.borrow();
    assert!(
        errors.is_empty(),
        "expected no error alerts, got {errors:?}"
    );
}
