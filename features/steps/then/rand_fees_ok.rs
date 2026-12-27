use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("calculated fees due and refund due shall always match the pricing formula")]
fn rand_fees_ok(app: &mut AppWorld) {
    assert!(app.check_count > 0);
    assert!(
        app.prop_failures.is_empty(),
        "random fee invariant failures: {:?}",
        app.prop_failures
    );
}
