use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("SQLite shall reject every invalid constraint violation")]
fn sqlite_rej_bad_rows(app: &mut AppWorld) {
    assert!(app.check_count > 0, "must exercise at least one constraint");
    assert!(
        app.prop_failures.is_empty(),
        "constraint failures: {:?}",
        app.prop_failures
    );
}
