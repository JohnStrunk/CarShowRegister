use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::verify_pdf_row_shading;

#[then(
    "the rendered PDF shall shade alternating data rows with #f2f2f2 and render headers and totals with #ebebeb bold"
)]
fn rpt_pdf_shading_ok(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    verify_pdf_row_shading(report).expect("PDF shading must match specification");
}
