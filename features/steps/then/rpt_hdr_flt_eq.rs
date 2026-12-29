use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every report page shall show filter text \"{expected}\"")]
fn rpt_hdr_flt_eq(app: &AppWorld, expected: String) {
    let report = app.last_report.as_ref().expect("generated report");
    assert!(!report.pages.is_empty(), "expected at least one page");
    for page in &report.pages {
        let joined = page.filter_lines.join(" ");
        assert_eq!(
            joined, expected,
            "page {} filter text mismatch: expected '{expected}', got '{joined}'",
            page.page_number
        );
        assert!(page.filter_block_height_pt > 0.0);
    }
}
