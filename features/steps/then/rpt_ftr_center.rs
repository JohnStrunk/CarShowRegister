use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every report page footer shall number pages sequentially in X/Y format in the center")]
fn rpt_ftr_center(app: &AppWorld) {
    let report = app.last_report.as_ref().expect("generated report");
    let total = report.pages.len();
    for (idx, page) in report.pages.iter().enumerate() {
        assert_eq!(page.page_number, idx + 1);
        assert_eq!(page.total_pages, total);
        assert_eq!(page.footer_center, format!("{}/{}", idx + 1, total));
    }
}
