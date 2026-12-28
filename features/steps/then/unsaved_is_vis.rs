use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the unsaved-changes modal shall be visible")]
fn unsaved_is_vis(app: &AppWorld) {
    let window = app.window();
    assert!(
        window.get_unsaved_modal_visible(),
        "expected unsaved-changes modal to be visible"
    );
    for label in ["Cancel", "Save", "Discard"] {
        let count = ElementHandle::find_by_accessible_label(window, label).count();
        assert!(
            count >= 1,
            "expected '{label}' button to be rendered in unsaved-changes modal"
        );
    }
}
