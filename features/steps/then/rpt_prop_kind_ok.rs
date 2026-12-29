use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all report sorting and totals invariants shall hold")]
fn rpt_prop_kind_ok(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "report sorting/totals property failures: {:?}",
        app.prop_failures
    );
}
