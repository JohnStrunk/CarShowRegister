use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every invalid payload shall be rejected without modifying the file")]
fn invalid_payloads_rej(app: &AppWorld) {
    assert!(
        app.prop_failures.is_empty(),
        "property test failures for invalid payloads: {:?}",
        app.prop_failures
    );
}
