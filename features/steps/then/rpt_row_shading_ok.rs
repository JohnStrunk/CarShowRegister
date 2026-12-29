use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::verify_report_row_shading_model;

#[then(
    "every report page row shading model shall alternate #f2f2f2 starting unshaded per page with #ebebeb totals"
)]
fn rpt_row_shading_ok(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    verify_report_row_shading_model(report).expect("row shading model must match specification");
}
