use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the generated report shall span multiple pages")]
fn rpt_multipage(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    assert!(
        report.pages.len() > 1,
        "expected multiple pages, got {}",
        report.pages.len()
    );
}
