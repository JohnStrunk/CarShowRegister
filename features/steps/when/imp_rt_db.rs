use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_export_helper::seed_csv_export_db;
use crate::steps::csv_import_helper::round_trip_db;

#[when("an exported seeded CSV is imported back into its source database")]
fn imp_rt_db(app: &mut AppWorld) {
    let db_path = app.ensure_temp_dir().join("rt-source.sqlite");
    seed_csv_export_db(&db_path);
    app.imp_summary = Some(round_trip_db(&db_path));
}
