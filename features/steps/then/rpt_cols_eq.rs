use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the report columns shall be \"{csv}\"")]
fn rpt_cols_eq(app: &AppWorld, csv: String) {
    let report = app.last_report.as_ref().expect("generated report");
    let expected: Vec<&str> = csv.split(',').collect();
    let actual: Vec<&str> = report.kind.columns().iter().map(|c| c.label).collect();
    assert_eq!(actual, expected);
}
