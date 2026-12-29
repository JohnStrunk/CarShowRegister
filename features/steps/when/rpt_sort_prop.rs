use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::run_sort_indicator_proptest;

#[when("report sort indicators are property-tested across all reports, columns, and directions")]
fn rpt_sort_prop(app: &mut AppWorld) {
    app.prop_failures = run_sort_indicator_proptest();
}
