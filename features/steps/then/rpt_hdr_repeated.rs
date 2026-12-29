use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every report page shall repeat the title \"{title}\" and column headings")]
fn rpt_hdr_repeated(app: &AppWorld, title: String) {
    let report = app.last_report.as_ref().expect("generated report");
    let expected_cols: Vec<&str> = report.kind.columns().iter().map(|c| c.label).collect();
    for page in &report.pages {
        assert_eq!(page.title, title);
        let actual_cols: Vec<&str> = page.columns.iter().map(|c| c.label).collect();
        assert_eq!(actual_cols, expected_cols);
        assert_eq!(page.wrapped_headers.len(), expected_cols.len());
    }
}
