use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the \"Add Person...\" button shall not be present")]
fn view_no_add_btn(app: &AppWorld) {
    let window = app.window();
    let count = ElementHandle::find_by_accessible_label(window, "Add Person...").count();
    assert_eq!(count, 0, "expected 'Add Person...' button to be absent");
}
