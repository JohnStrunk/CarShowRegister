use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("no show database shall be active")]
fn no_active_db(app: &AppWorld) {
    assert!(
        !app.controller().has_active_database(),
        "expected no active show database"
    );
    assert!(
        app.window().get_active_database_path().is_empty(),
        "expected active database path display to be empty"
    );
}
