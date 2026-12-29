use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then(
    "the report rows shall be sorted ascending by owner name with checkmark membership and comma-separated vehicle numbers"
)]
fn rpt_owners_ok(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    let data_rows: Vec<Vec<String>> = report
        .pages
        .iter()
        .flat_map(|p| p.rows.iter())
        .filter(|r| !r.is_totals)
        .map(|r| r.cells.iter().map(|lines| lines.join(" ")).collect())
        .collect();
    assert_eq!(data_rows.len(), 3);
    assert_eq!(data_rows[0][0], "Adams, Bob");
    assert_eq!(data_rows[0][1], "");
    assert_eq!(data_rows[0][2], "555-222-3333");
    assert_eq!(data_rows[0][3], "bob@example.com");
    assert_eq!(data_rows[0][4], "1, 10");
    assert_eq!(data_rows[0][5], "$198");

    assert_eq!(data_rows[1][0], "Adams, Carol");
    assert_eq!(data_rows[1][1], "✓");
    assert_eq!(data_rows[1][2], "");
    assert_eq!(data_rows[1][3], "carol@example.com");
    assert_eq!(data_rows[1][4], "11");
    assert_eq!(data_rows[1][5], "($39)");

    assert_eq!(data_rows[2][0], "smith, Alice");
    assert_eq!(data_rows[2][1], "✓");
    assert_eq!(data_rows[2][4], "12");
    assert_eq!(data_rows[2][5], "$0");
}
