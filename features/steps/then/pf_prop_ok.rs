use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all person form property invariants shall hold")]
fn pf_prop_ok(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "person form property invariant failures: {:?}",
        app.prop_failures
    );
}
