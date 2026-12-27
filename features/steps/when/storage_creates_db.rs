use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("show-storage creates a new database at that target path")]
fn storage_creates_db(app: &mut AppWorld) {
    let path = app.target_path.clone().expect("target path must be seeded");
    let result = ShowDatabase::create_new(&path);
    if let Ok(ref db) = result {
        app.created_db_path = Some(db.path().to_path_buf());
    }
    app.create_result = Some(result);
}
