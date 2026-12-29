use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the report rows shall be sorted numerically ascending by vehicle number")]
fn rpt_vehicles_ok(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    let data_rows: Vec<Vec<String>> = report
        .pages
        .iter()
        .flat_map(|p| p.rows.iter())
        .filter(|r| !r.is_totals)
        .map(|r| r.cells.iter().map(|lines| lines.join(" ")).collect())
        .collect();
    let numbers: Vec<&str> = data_rows.iter().map(|r| r[0].as_str()).collect();
    assert_eq!(numbers, vec!["1", "10", "11", "12"]);
    assert_eq!(data_rows[0][4], "Adams, Bob");
    assert_eq!(data_rows[0][5], "");
    assert_eq!(data_rows[0][6], "");
    assert_eq!(data_rows[0][7], "555-222-3333");
    assert_eq!(data_rows[1][5], "✓");
    assert_eq!(data_rows[2][4], "Adams, Carol");
    assert_eq!(data_rows[2][5], "");
    assert_eq!(data_rows[2][6], "✓");
    assert_eq!(data_rows[3][5], "✓");
    assert_eq!(data_rows[3][6], "✓");
}
