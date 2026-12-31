use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_import_helper::header_only_import_csv;

#[given("a header-only registration CSV file is ready to import")]
fn csv_open_empty(app: &mut AppWorld) {
    let path = app.ensure_temp_dir().join("empty-import.csv");
    std::fs::write(&path, header_only_import_csv()).expect("write empty import csv");
    *app.dialogs.next_csv_open.borrow_mut() = Some(path);
}
