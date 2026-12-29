use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all report row shading invariants shall hold")]
fn rpt_prop_shading_ok(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "report row shading property failures: {:?}",
        app.prop_failures
    );
}
