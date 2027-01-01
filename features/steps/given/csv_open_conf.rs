use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_import_helper::conflicting_import_csv;

#[given("a conflicting registration CSV file is ready to import")]
fn csv_open_conf(app: &mut AppWorld) {
    let path = app.ensure_temp_dir().join("conflict-import.csv");
    std::fs::write(&path, conflicting_import_csv()).expect("write conflict import csv");
    *app.dialogs.next_csv_open.borrow_mut() = Some(path);
}
