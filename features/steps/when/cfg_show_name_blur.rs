use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer edits show name to \"{value}\" and blurs")]
fn cfg_show_name_blur(app: &AppWorld, value: String) {
    let window = app.window();
    window.invoke_config_show_name_edited(value.into());
    window.invoke_config_show_name_blur();
}
