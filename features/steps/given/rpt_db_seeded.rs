use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;
use crate::steps::report_helper::seed_reports_sample_db;

#[given("a show database is seeded with owners, vehicles, vendors, and t-shirts")]
fn rpt_db_seeded(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("reports-sample.sqlite");
    seed_reports_sample_db(&db_path);
    app.existing_file = Some(db_path);
}
