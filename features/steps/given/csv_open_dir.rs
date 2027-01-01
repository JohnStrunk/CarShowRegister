use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("the CSV open dialog will confirm an unreadable directory path")]
fn csv_open_dir(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir().join("unreadable-csv-dir");
    std::fs::create_dir_all(&dir).expect("create dir for unreadable csv test");
    *app.dialogs.next_csv_open.borrow_mut() = Some(dir);
}
