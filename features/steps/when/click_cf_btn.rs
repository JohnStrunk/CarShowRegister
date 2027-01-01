use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::when;

use crate::steps::app_world::{AppWorld, click_element_center};

#[when("the organizer clicks \"{label}\" in the import conflict modal")]
fn click_cf_btn(app: &AppWorld, label: String) {
    let window = app.window();
    assert!(
        window.get_import_conflict_visible(),
        "expected import conflict modal to be visible before clicking '{label}'"
    );
    let btn = ElementHandle::find_by_accessible_label(window, &label)
        .next()
        .unwrap_or_else(|| panic!("expected '{label}' button in import conflict modal"));
    click_element_center(window, &btn);
}
