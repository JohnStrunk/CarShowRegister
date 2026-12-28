use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"{label}\" on the Configuration tab")]
fn cfg_tab_btn(app: &mut AppWorld, label: String) {
    match label.as_str() {
        "Save" => app.window().invoke_config_save_clicked(),
        "Reset" => app.window().invoke_config_reset_clicked(),
        "Close Database" => app.window().invoke_close_database_clicked(),
        other => panic!("unexpected Configuration tab button '{other}'"),
    }
}
