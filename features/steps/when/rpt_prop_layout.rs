use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::run_pagination_proptest;

#[when("report wrapping and pagination are property-tested across random rows and metadata")]
fn rpt_prop_layout(app: &mut AppWorld) {
    app.prop_failures = run_pagination_proptest();
}
