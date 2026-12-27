use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("every higher schema version shall be rejected without modifying the file")]
fn rand_higher_rej(app: &mut AppWorld) {
    assert!(app.check_count > 0, "must check random higher versions");
    assert!(
        app.prop_failures.is_empty(),
        "higher schema version failures: {:?}",
        app.prop_failures
    );
}
