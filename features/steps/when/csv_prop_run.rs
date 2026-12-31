use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_export_helper::run_csv_export_proptest;

#[when("vehicle CSV export is evaluated across random registrations")]
fn csv_prop_run(app: &mut AppWorld) {
    app.csv_prop_failures = run_csv_export_proptest();
}
