use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all table totals invariants shall hold")]
fn totals_prop_ok(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "table totals property check failed:\n{}",
        app.prop_failures.join("\n")
    );
}
