use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_export_helper::seed_non_vehicle_db;

#[given("a show database is seeded with only non-vehicle registrations")]
fn csv_db_no_veh(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("csv-no-vehicles.sqlite");
    seed_non_vehicle_db(&db_path);
    app.existing_file = Some(db_path.clone());
    app.dialogs.next_open.replace(Some(db_path));
}
