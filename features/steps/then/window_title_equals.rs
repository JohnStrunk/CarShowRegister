use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the window title shall equal \"{expected}\"")]
fn window_title_equals(app: &AppWorld, expected: String) {
    let actual = app.window().get_window_title().to_string();
    assert_eq!(
        actual, expected,
        "expected window title '{expected}', got '{actual}'"
    );
}
