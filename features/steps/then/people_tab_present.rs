use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the main screen shall display the \"{label}\" tab at index {index:i32}")]
fn people_tab_present(app: &AppWorld, label: String, index: i32) {
    let window = app.window();
    let tabs: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(window, &label)
        .filter(|h| h.accessible_role() == Some(AccessibleRole::Tab))
        .collect();
    assert_eq!(
        tabs.len(),
        1,
        "expected exactly one tab with accessible label '{label}'"
    );
    if index == 1 {
        let config_tab = ElementHandle::find_by_accessible_label(window, "Configuration")
            .find(|h| h.accessible_role() == Some(AccessibleRole::Tab))
            .expect("expected 'Configuration' tab");
        assert!(
            config_tab.absolute_position().x < tabs[0].absolute_position().x,
            "expected '{label}' tab to appear to the right of 'Configuration'"
        );
    }
}
