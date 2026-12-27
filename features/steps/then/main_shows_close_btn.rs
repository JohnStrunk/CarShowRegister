use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the main screen shall display the \"Close Database\" button")]
fn main_shows_close_btn(app: &AppWorld) {
    let window = app.window();
    assert_eq!(
        window.get_active_view().as_str(),
        "main",
        "expected active view 'main' before asserting 'Close Database' button"
    );
    let btn = ElementHandle::find_by_accessible_label(window, "Close Database").next();
    assert!(
        btn.is_some(),
        "expected rendered 'Close Database' button in main view"
    );
}
