use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all CSV import property checks shall pass")]
fn imp_prop_ok(app: &AppWorld) {
    assert!(
        app.imp_prop_failures.is_empty(),
        "CSV import property checks failed: {:?}",
        app.imp_prop_failures
    );
}
