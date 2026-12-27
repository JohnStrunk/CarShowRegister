use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("a target path for a new show database does not exist")]
fn new_target_missing(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    app.target_path = Some(dir.join("new-show.sqlite"));
}
