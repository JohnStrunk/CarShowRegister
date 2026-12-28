use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the bottom status bar shall display the active database path")]
fn status_bar_path(app: &AppWorld) {
    let window = app.window();
    assert_eq!(window.get_active_view().as_str(), "main");
    let expected = app
        .controller()
        .active_database_path()
        .expect("controller must hold an active database path");
    assert_eq!(
        window.get_active_database_path().as_str(),
        expected,
        "expected status bar path '{expected}', got '{}'",
        window.get_active_database_path()
    );
    let status_el = ElementHandle::find_by_accessible_label(window, "Status bar")
        .next()
        .expect("expected rendered status bar element");
    let path_el = ElementHandle::find_by_accessible_label(window, &expected)
        .next()
        .expect("expected rendered active database path element");
    assert!(
        path_el.absolute_position().y >= status_el.absolute_position().y,
        "expected active database path inside bottom status bar"
    );
}
