use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all People table property invariants shall hold")]
fn people_prop_ok(app: &mut AppWorld) {
    assert!(app.check_count > 0, "expected property checks to execute");
    assert!(
        app.prop_failures.is_empty(),
        "People table property failures: {:?}",
        app.prop_failures
    );
}
