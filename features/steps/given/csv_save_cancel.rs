use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("the CSV save dialog will be canceled")]
fn csv_save_cancel(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let unused_target = dir.join("canceled-export.csv");
    app.csv_export_target = Some(unused_target);
    app.dialogs.next_csv_save.replace(None);
}
