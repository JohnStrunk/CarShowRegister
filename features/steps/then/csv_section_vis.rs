use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the Import/Export tab shall display the \"{label}\" section")]
fn csv_section_vis(app: &AppWorld, label: String) {
    let window = app.window();
    assert_eq!(
        window.get_active_tab_index(),
        7,
        "expected Import/Export tab (index 7) to be selected"
    );
    let section = ElementHandle::find_by_accessible_label(window, &label).next();
    assert!(
        section.is_some(),
        "expected rendered '{label}' section in Import/Export tab"
    );
}
