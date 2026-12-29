use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the printed report first column values shall be \"{expected}\"")]
fn rpt_printed_first_col(app: &AppWorld, expected: String) {
    let printed = app.dialogs.printed_reports.borrow();
    let report = printed.last().expect("expected a printed report");
    let actual: Vec<String> = report
        .pages
        .iter()
        .flat_map(|p| p.rows.iter())
        .filter(|r| !r.is_totals)
        .map(|r| r.cells[0].join(" "))
        .collect();
    let expected_vec: Vec<&str> = expected.split(',').map(str::trim).collect();
    assert_eq!(actual, expected_vec);
}
