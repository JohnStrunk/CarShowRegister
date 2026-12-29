use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the \"{label}\" button shall not be present")]
fn view_no_add_btn(app: &AppWorld, label: String) {
    let window = app.window();
    let count = ElementHandle::find_by_accessible_label(window, &label).count();
    assert_eq!(count, 0, "expected '{label}' button to be absent");
}
