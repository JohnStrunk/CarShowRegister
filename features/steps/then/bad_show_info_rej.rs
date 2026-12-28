use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every invalid show info update shall be rejected")]
fn bad_show_info_rej(app: &mut AppWorld) {
    assert!(app.check_count >= 5);
    assert!(
        app.prop_failures.is_empty(),
        "unexpectedly accepted invalid show info: {:?}",
        app.prop_failures
    );
}
