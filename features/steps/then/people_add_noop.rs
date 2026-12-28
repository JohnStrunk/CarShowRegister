use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("clicking \"Add Person...\" shall leave the People tab unchanged")]
fn people_add_noop(app: &AppWorld) {
    let window = app.window();
    assert_eq!(window.get_active_view().as_str(), "main");
    assert_eq!(window.get_active_tab_index(), 1);
    assert_eq!(window.get_active_tab_label().as_str(), "People");
    assert!(!window.get_error_modal_visible());
    assert!(!window.get_unsaved_modal_visible());
    assert_eq!(window.get_people_rows().row_count(), 5);
}
