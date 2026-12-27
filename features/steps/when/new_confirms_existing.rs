use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"New...\" and confirms that existing file")]
fn new_confirms_existing(app: &mut AppWorld) {
    let path = app
        .existing_file
        .clone()
        .expect("existing file path must be seeded");
    *app.dialogs.next_save.borrow_mut() = Some(path);
    app.window().invoke_new_clicked();
}
