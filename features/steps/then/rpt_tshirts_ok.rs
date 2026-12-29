use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the report rows shall show dash for zero shirt quantities and overall amount due")]
fn rpt_tshirts_ok(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    let data_rows: Vec<Vec<String>> = report
        .pages
        .iter()
        .flat_map(|p| p.rows.iter())
        .filter(|r| !r.is_totals)
        .map(|r| r.cells.iter().map(|lines| lines.join(" ")).collect())
        .collect();
    assert_eq!(data_rows.len(), 2);
    // Bob Adams: owed $238, paid $40 => due $198
    assert_eq!(
        data_rows[0],
        vec![
            "Adams, Bob",
            "555-222-3333",
            "-",
            "2",
            "-",
            "1",
            "-",
            "-",
            "$198"
        ]
    );
    // Carol Adams: owed $61, paid $100 => due ($39)
    assert_eq!(
        data_rows[1],
        vec!["Adams, Carol", "", "1", "-", "-", "-", "-", "2", "($39)"]
    );
}
