use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every invalid booth or shirt mutation shall be rejected")]
fn bad_items_rej(app: &mut AppWorld) {
    assert!(app.check_count > 0);
    assert!(
        app.prop_failures.is_empty(),
        "invalid booth/shirt failures: {:?}",
        app.prop_failures
    );
}
