use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every report page shall omit filter text")]
fn rpt_hdr_flt_none(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    assert!(!report.pages.is_empty(), "expected at least one page");
    for page in &report.pages {
        assert!(
            page.filter_lines.is_empty(),
            "expected no filter lines on page {}, got {:?}",
            page.page_number,
            page.filter_lines
        );
        assert_eq!(page.filter_block_height_pt, 0.0);
    }
}
