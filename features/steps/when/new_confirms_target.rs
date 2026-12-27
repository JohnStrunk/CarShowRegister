use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"New...\" and confirms that target path")]
fn new_confirms_target(app: &mut AppWorld) {
    let path = app
        .target_path
        .clone()
        .expect("target path for new database must be seeded");
    *app.dialogs.next_save.borrow_mut() = Some(path);
    app.window().invoke_new_clicked();
}
