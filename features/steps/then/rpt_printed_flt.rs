use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every printed report page shall show filter text \"{expected}\"")]
fn rpt_printed_flt(app: &AppWorld, expected: String) {
    let printed = app.dialogs.printed_reports.borrow();
    let report = printed.last().expect("expected a printed report");
    assert!(!report.pages.is_empty(), "expected at least one page");
    for page in &report.pages {
        let joined = page.filter_lines.join(" ");
        assert_eq!(
            joined, expected,
            "page {} filter text mismatch: expected '{expected}', got '{joined}'",
            page.page_number
        );
        assert!(
            page.filter_block_height_pt > 0.0,
            "expected positive filter_block_height_pt on page {}",
            page.page_number
        );
    }
}
