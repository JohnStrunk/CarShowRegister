use rstest_bdd_macros::when;

use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[when("show-storage initializes a new show database")]
fn init_schema_db(app: &mut AppWorld) {
    let target = app
        .target_path
        .clone()
        .expect("target_path must be initialized");
    let db = ShowDatabase::create_new(&target).expect("create_new should succeed");
    app.created_db_path = Some(db.path().to_path_buf());
    app.active_db = Some(db);
}
