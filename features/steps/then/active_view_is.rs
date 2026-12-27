use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the active view shall be \"{expected}\"")]
fn active_view_is(app: &AppWorld, expected: String) {
    let actual = app.window().get_active_view().to_string();
    assert_eq!(
        actual, expected,
        "expected active view '{expected}', got '{actual}'"
    );
}
