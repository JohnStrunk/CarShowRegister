use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::run_row_shading_proptest;

#[when("report row shading is property-tested across random reports and row counts")]
fn rpt_prop_shading(app: &mut AppWorld) {
    app.prop_failures = run_row_shading_proptest();
}
