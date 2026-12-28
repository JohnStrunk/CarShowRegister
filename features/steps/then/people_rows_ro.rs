use i_slint_backend_testing::{AccessibleRole, ElementQuery};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all People table cells including Member checkboxes shall be read-only")]
fn people_rows_ro(app: &AppWorld) {
    let window = app.window();
    let checkboxes = ElementQuery::from_root(window)
        .match_accessible_role(AccessibleRole::Checkbox)
        .find_all();
    assert!(
        !checkboxes.is_empty(),
        "expected at least one Member checkbox in the People table"
    );
    for cb in checkboxes {
        assert_eq!(
            cb.accessible_enabled(),
            Some(false),
            "expected Member checkbox to be read-only (disabled)"
        );
    }
    let inputs = ElementQuery::from_root(window)
        .match_accessible_role(AccessibleRole::TextInput)
        .find_all();
    assert!(
        inputs.is_empty(),
        "expected no editable TextInput elements on the People tab"
    );
}
