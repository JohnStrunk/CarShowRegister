use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("show-storage attempts to create a new database at that existing file path")]
fn storage_create_existing(app: &mut AppWorld) {
    let path = app
        .existing_file
        .clone()
        .expect("existing file path must be seeded");
    app.create_result = Some(ShowDatabase::create_new(&path));
}
