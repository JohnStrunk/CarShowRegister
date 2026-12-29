use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the report page setup shall be US Letter portrait with 0.5 inch margins")]
fn rpt_page_setup(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    let spec = report.page_spec;
    assert_eq!(spec.width_pt, 612.0);
    assert_eq!(spec.height_pt, 792.0);
    assert_eq!(spec.margin_pt, 36.0);
    assert!(spec.height_pt > spec.width_pt);
}
