use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer selects \"Close Database\"")]
fn close_db_selected(app: &mut AppWorld) {
    app.window().invoke_close_database_clicked();
}
