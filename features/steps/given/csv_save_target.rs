use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("the CSV save dialog will confirm a target file named \"{name}\"")]
fn csv_save_target(app: &mut AppWorld, name: String) {
    let dir = app.ensure_temp_dir();
    let target = dir.join(name);
    app.csv_export_target = Some(target.clone());
    app.dialogs.next_csv_save.replace(Some(target));
}
