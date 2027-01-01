use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

const TAB_ORDER: [&str; 9] = [
    "Configuration",
    "People",
    "Owners",
    "Vehicles",
    "Vendors",
    "Shirts",
    "Cards",
    "Import/Export",
    "About",
];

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
    let idx = usize::try_from(index).expect("tab index must be non-negative");
    if idx > 0 {
        let prev_label = TAB_ORDER
            .get(idx - 1)
            .unwrap_or_else(|| panic!("unexpected tab index {idx}"));
        let prev_tab = ElementHandle::find_by_accessible_label(window, prev_label)
            .find(|h| h.accessible_role() == Some(AccessibleRole::Tab))
            .unwrap_or_else(|| panic!("expected '{prev_label}' tab"));
        assert!(
            prev_tab.absolute_position().x < tabs[0].absolute_position().x,
            "expected '{label}' tab (index {idx}) to appear to the right of '{prev_label}'"
        );
    }
}
