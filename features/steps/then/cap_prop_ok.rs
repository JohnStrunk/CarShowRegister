use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all word capitalization property invariants shall hold")]
fn cap_prop_ok(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "word capitalization property failures: {:?}",
        app.prop_failures
    );
}
