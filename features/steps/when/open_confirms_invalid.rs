use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"Open...\" and confirms that non-SQLite file")]
fn open_confirms_invalid(app: &mut AppWorld) {
    let path = app
        .existing_file
        .clone()
        .expect("non-SQLite fixture path must be seeded");
    *app.dialogs.next_open.borrow_mut() = Some(path);
    app.window().invoke_open_clicked();
}
