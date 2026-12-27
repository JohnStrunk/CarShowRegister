use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every attempt shall fail without modifying the existing file")]
fn rand_overwrites_rej(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "property test failures for refused overwrites: {:?}",
        app.prop_failures
    );
}
