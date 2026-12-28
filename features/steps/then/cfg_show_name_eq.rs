use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the Configuration show name shall be \"{expected}\"")]
fn cfg_show_name_eq(app: &AppWorld, expected: String) {
    assert_eq!(app.window().get_config_show_name().as_str(), expected);
}
