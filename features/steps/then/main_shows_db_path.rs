use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the main screen shall display the active database path")]
fn main_shows_db_path(app: &AppWorld) {
    let window = app.window();
    assert_eq!(
        window.get_active_view().as_str(),
        "main",
        "expected active view 'main' before asserting active database path"
    );
    let expected = app
        .controller()
        .active_database_path()
        .expect("controller must hold an active database path");
    let displayed = window.get_active_database_path().to_string();
    assert_eq!(
        displayed, expected,
        "expected displayed path '{expected}', got '{displayed}'"
    );
    let path_el = ElementHandle::find_by_accessible_label(window, &expected).next();
    assert!(
        path_el.is_some(),
        "expected rendered active database path element for '{expected}'"
    );
}
