use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"Open...\" and confirms that database file")]
fn open_confirms_db(app: &mut AppWorld) {
    let path = app
        .existing_file
        .clone()
        .expect("existing database path must be seeded");
    *app.dialogs.next_open.borrow_mut() = Some(path);
    app.window().invoke_open_clicked();
}
