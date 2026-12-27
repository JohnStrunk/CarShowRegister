use rstest_bdd_macros::given;

use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[given("a new schema version 1 show database is open")]
fn schema_v1_open(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("schema-v1.sqlite");
    let db = ShowDatabase::create_new(&db_path).expect("failed to create schema v1 database");
    app.created_db_path = Some(db.path().to_path_buf());
    app.active_db = Some(db);
}
