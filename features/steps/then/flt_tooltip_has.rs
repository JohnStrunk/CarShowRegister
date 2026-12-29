use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("a non-empty filter tooltip shall be visible containing \"{substring}\"")]
fn flt_tooltip_has(app: &AppWorld, substring: String) {
    let window = app.window();
    assert!(
        window.get_tooltip_visible(),
        "expected filter tooltip to be visible"
    );
    let actual = window.get_active_tooltip().to_string();
    assert!(
        !actual.trim().is_empty(),
        "expected non-empty filter tooltip text"
    );
    assert!(
        actual.contains(&substring),
        "expected filter tooltip '{actual}' to contain '{substring}'"
    );
}
