use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every created file shall end with \".sqlite\" and have a valid SQLite 3 header")]
fn rand_stems_valid_db(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "property test failures for random stems: {:?}",
        app.prop_failures
    );
}
