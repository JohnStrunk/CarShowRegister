use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all Pass 1 person property checks shall pass")]
fn imp_p1_prop_ok(app: &AppWorld) {
    assert!(
        app.imp_prop_failures.is_empty(),
        "Pass 1 property checks failed: {:?}",
        app.imp_prop_failures
    );
}
