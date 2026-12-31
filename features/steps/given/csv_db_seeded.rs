use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_export_helper::seed_csv_export_db;

#[given("a show database is seeded for vehicle CSV export")]
fn csv_db_seeded(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("csv-export-sample.sqlite");
    seed_csv_export_db(&db_path);
    app.existing_file = Some(db_path.clone());
    app.dialogs.next_open.replace(Some(db_path));
}
