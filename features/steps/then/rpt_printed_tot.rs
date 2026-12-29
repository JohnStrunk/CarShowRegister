use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the printed report totals row shall contain \"{expected}\"")]
fn rpt_printed_tot(app: &AppWorld, expected: String) {
    let printed = app.dialogs.printed_reports.borrow();
    let report = printed.last().expect("expected a printed report");
    let totals = report
        .pages
        .iter()
        .flat_map(|p| p.rows.iter())
        .find(|r| r.is_totals)
        .expect("expected a totals row in printed report");
    let joined = totals
        .cells
        .iter()
        .map(|lines| lines.join(" "))
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(
        joined.contains(&expected),
        "expected printed totals row '{joined}' to contain '{expected}'"
    );
}
