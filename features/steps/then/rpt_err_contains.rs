use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("an error alert shall be displayed containing \"{needle}\"")]
fn rpt_err_contains(app: &AppWorld, needle: String) {
    let errors = app.dialogs.errors.borrow();
    assert!(
        errors.iter().any(|e| e.contains(&needle)),
        "expected error containing '{needle}', got {errors:?}"
    );
}
