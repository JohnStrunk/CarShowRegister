use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_import_helper::clean_import_csv;

#[given("a clean registration CSV file is ready to import")]
fn csv_open_clean(app: &mut AppWorld) {
    let path = app.ensure_temp_dir().join("clean-import.csv");
    std::fs::write(&path, clean_import_csv()).expect("write clean import csv");
    *app.dialogs.next_csv_open.borrow_mut() = Some(path);
}
