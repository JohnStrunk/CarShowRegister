use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all case-insensitive text sorting checks shall pass")]
fn text_sort_ci_ok(app: &AppWorld) {
    assert!(app.check_count > 0, "expected checks to execute");
    assert!(
        app.prop_failures.is_empty(),
        "case-insensitive text sorting failures: {:?}",
        app.prop_failures
    );
}
