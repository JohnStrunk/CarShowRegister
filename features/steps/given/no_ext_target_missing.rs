use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("a target path without an extension does not exist")]
fn no_ext_target_missing(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    app.target_path = Some(dir.join("spring-show"));
}
