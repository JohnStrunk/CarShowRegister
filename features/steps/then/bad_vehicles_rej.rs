use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every invalid vehicle shall be rejected")]
fn bad_vehicles_rej(app: &mut AppWorld) {
    assert!(app.check_count > 0);
    assert!(
        app.prop_failures.is_empty(),
        "invalid vehicle failures: {:?}",
        app.prop_failures
    );
}
