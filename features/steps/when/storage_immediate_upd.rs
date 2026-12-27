use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("show-storage creates a new database and executes an immediate update")]
fn storage_immediate_upd(app: &mut AppWorld) {
    let path = app.target_path.clone().expect("target path must be seeded");
    let res = ShowDatabase::create_new(&path);
    if let Ok(db) = res {
        app.created_db_path = Some(db.path().to_path_buf());
        if let Err(err) = db.set_user_version(42) {
            app.create_result = Some(Err(err));
            return;
        }
        app.create_result = Some(Ok(db));
    } else {
        app.create_result = Some(res);
    }
}
