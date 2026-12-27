use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("a native error alert shall have been displayed with a non-empty message")]
fn error_alert_shown(app: &AppWorld) {
    let errors = app.dialogs.errors.borrow();
    assert_eq!(
        errors.len(),
        1,
        "expected exactly 1 native error alert, got {errors:?}"
    );
    assert!(
        !errors[0].trim().is_empty(),
        "expected non-empty error alert message"
    );
}
