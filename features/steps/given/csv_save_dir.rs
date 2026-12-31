use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("the CSV save dialog will confirm an unwritable directory path")]
fn csv_save_dir(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let bad_target = dir.join("not-a-file.csv");
    std::fs::create_dir_all(&bad_target).expect("create blocking directory at target CSV path");
    app.csv_export_target = Some(bad_target.clone());
    app.dialogs.next_csv_save.replace(Some(bad_target));
}
