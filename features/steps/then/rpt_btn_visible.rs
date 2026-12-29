use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the Reports tab shall display report button \"{label}\"")]
fn rpt_btn_visible(app: &AppWorld, label: String) {
    let window = app.window();
    let count = ElementHandle::find_by_accessible_label(window, &label)
        .filter(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .count();
    assert_eq!(
        count, 1,
        "expected exactly one report button labeled '{label}', found {count}"
    );
}
