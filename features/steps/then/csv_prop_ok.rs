use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all vehicle CSV export property checks shall pass")]
fn csv_prop_ok(app: &AppWorld) {
    assert!(
        app.csv_prop_failures.is_empty(),
        "vehicle CSV export property checks failed: {:?}",
        app.csv_prop_failures
    );
}
