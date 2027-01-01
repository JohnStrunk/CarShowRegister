use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the import summary shall report zero added and zero updated records")]
fn imp_sum_zero(app: &AppWorld) {
    let summary = app.imp_summary.expect("import summary");
    assert_eq!(summary.people_added, 0);
    assert_eq!(summary.people_updated, 0);
    assert_eq!(summary.vehicles_added, 0);
    assert_eq!(summary.vehicles_updated, 0);
}
