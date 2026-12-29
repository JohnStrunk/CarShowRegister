use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the printed report body row count shall be {expected:usize}")]
fn rpt_printed_cnt(app: &AppWorld, expected: usize) {
    let printed = app.dialogs.printed_reports.borrow();
    let report = printed.last().expect("expected a printed report");
    let count = report
        .pages
        .iter()
        .flat_map(|p| p.rows.iter())
        .filter(|r| !r.is_totals)
        .count();
    assert_eq!(count, expected);
}
