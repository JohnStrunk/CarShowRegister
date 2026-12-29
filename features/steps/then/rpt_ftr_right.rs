use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every report page footer shall show \"{expected}\" on the right")]
fn rpt_ftr_right(app: &AppWorld, expected: String) {
    let report = app.last_report.as_ref().expect("generated report");
    for page in &report.pages {
        assert_eq!(page.footer_right, expected);
    }
}
