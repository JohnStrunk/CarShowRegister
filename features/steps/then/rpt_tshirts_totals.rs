use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the report totals row shall sum shirt quantities per size and total amount due")]
fn rpt_tshirts_totals(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    let totals = report
        .pages
        .iter()
        .flat_map(|p| p.rows.iter())
        .find(|r| r.is_totals)
        .expect("totals row");
    let cells: Vec<String> = totals.cells.iter().map(|l| l.join(" ")).collect();
    assert_eq!(
        cells,
        vec!["Total (2)", "", "1", "2", "-", "1", "-", "2", "$159"]
    );
}
