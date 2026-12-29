use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all report pagination and wrapping invariants shall hold")]
fn rpt_prop_layout_ok(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "report pagination property failures: {:?}",
        app.prop_failures
    );
}
