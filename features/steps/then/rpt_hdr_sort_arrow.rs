use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::verify_page_sort_arrow;

#[then("every report page shall show sort arrow \"{arrow}\" only on column \"{column}\"")]
fn rpt_hdr_sort_arrow(app: &AppWorld, arrow: String, column: String) {
    let report = app.last_report.as_ref().expect("generated report");
    assert!(!report.pages.is_empty(), "expected at least one page");
    if let Err(err) = verify_page_sort_arrow(report, &column, &arrow) {
        panic!("{err}");
    }
}
