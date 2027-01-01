use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_import_helper::run_csv_import_roundtrip_proptest;

#[when("vehicle CSV import round-trip is evaluated across random registrations")]
fn imp_prop_rt(app: &mut AppWorld) {
    app.imp_prop_failures = run_csv_import_roundtrip_proptest();
}
