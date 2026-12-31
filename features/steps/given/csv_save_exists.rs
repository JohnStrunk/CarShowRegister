use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("an existing CSV target file named \"{name}\" contains \"{content}\"")]
fn csv_save_exists(app: &mut AppWorld, name: String, content: String) {
    let dir = app.ensure_temp_dir();
    let target = dir.join(name);
    std::fs::write(&target, content).expect("seed existing CSV file");
    app.csv_export_target = Some(target.clone());
    app.dialogs.next_csv_save.replace(Some(target));
}
