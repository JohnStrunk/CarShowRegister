use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the printed report row {idx:usize} first cell shall be \"{expected}\"")]
fn rpt_printed_row1(app: &AppWorld, idx: usize, expected: String) {
    let printed = app.dialogs.printed_reports.borrow();
    let report = printed.last().expect("expected a printed report");
    let rows: Vec<String> = report
        .pages
        .iter()
        .flat_map(|p| p.rows.iter())
        .filter(|r| !r.is_totals)
        .map(|r| r.cells[0].join(" "))
        .collect();
    assert_eq!(rows.get(idx).map(String::as_str), Some(expected.as_str()));
}
