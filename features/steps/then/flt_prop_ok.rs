use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all view table filter property invariants shall hold")]
fn flt_prop_ok(app: &AppWorld) {
    assert!(
        app.check_count > 0,
        "expected at least one property check to run"
    );
    assert!(
        app.prop_failures.is_empty(),
        "view table filter property failures:\n{}",
        app.prop_failures.join("\n")
    );
}
