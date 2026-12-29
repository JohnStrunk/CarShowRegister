use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("an active database shall remain open")]
fn rpt_db_open(app: &AppWorld) {
    assert!(
        app.controller().has_active_database(),
        "expected active database to remain open"
    );
}
