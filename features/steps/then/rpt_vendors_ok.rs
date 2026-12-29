use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the report shall list one row per vendor booth record sorted ascending by vendor name")]
fn rpt_vendors_ok(app: &AppWorld) {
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
    assert_eq!(data_rows[0][3], "2");
    assert_eq!(data_rows[0][5], "$198");
    assert_eq!(data_rows[1][0], "Adams, Bob");
    assert_eq!(data_rows[1][3], "1");
    assert_eq!(data_rows[1][5], "$198");
    assert_eq!(data_rows[2][0], "Zebra, Zack");
    assert_eq!(data_rows[2][3], "4");
    assert_eq!(data_rows[2][5], "$0");
}
