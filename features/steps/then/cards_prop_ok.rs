use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all windshield card invariants shall hold")]
fn cards_prop_ok(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "property test failures: {:?}",
        app.prop_failures
    );
}
