use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all report sort indicator invariants shall hold")]
fn rpt_sort_prop_ok(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "report sort indicator failures:\n{}",
        app.prop_failures.join("\n")
    );
}
