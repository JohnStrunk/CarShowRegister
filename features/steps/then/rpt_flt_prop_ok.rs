use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all filtered report pagination invariants shall hold")]
fn rpt_flt_prop_ok(app: &AppWorld) {
    assert!(
        app.check_count > 0,
        "expected at least one filtered report property check"
    );
    assert!(
        app.prop_failures.is_empty(),
        "filtered report property failures:\n{}",
        app.prop_failures.join("\n")
    );
}
