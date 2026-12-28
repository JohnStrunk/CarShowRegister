use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the unsaved-changes modal shall not be visible")]
fn unsaved_not_vis(app: &AppWorld) {
    assert!(
        !app.window().get_unsaved_modal_visible(),
        "expected unsaved-changes modal to be hidden"
    );
}
