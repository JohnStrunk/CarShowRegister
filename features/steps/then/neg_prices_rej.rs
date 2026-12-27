use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every negative price update shall be rejected")]
fn neg_prices_rej(app: &mut AppWorld) {
    assert!(app.check_count > 0);
    assert!(
        app.prop_failures.is_empty(),
        "negative price failures: {:?}",
        app.prop_failures
    );
}
