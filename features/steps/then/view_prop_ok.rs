use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all view table property invariants shall hold")]
fn view_prop_ok(app: &AppWorld) {
    assert!(
        app.check_count > 0,
        "expected property checks to execute at least once"
    );
    assert!(
        app.prop_failures.is_empty(),
        "view table property failures: {:?}",
        app.prop_failures
    );
}
