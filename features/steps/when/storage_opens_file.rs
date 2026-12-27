use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("show-storage opens that existing file")]
fn storage_opens_file(app: &mut AppWorld) {
    let path = app
        .existing_file
        .clone()
        .expect("existing file path must be seeded");
    app.open_result = Some(ShowDatabase::open_existing(&path));
}
