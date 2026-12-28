use i_slint_backend_testing::{AccessibleRole, ElementQuery};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("all \"{table}\" table checkboxes shall be read-only")]
fn view_rows_ro(app: &AppWorld, table: String) {
    let window = app.window();
    let checkboxes = ElementQuery::from_root(window)
        .match_accessible_role(AccessibleRole::Checkbox)
        .find_all();
    assert!(
        !checkboxes.is_empty(),
        "expected at least one checkbox on '{table}' tab"
    );
    for cb in checkboxes {
        assert_eq!(
            cb.accessible_enabled(),
            Some(false),
            "expected checkbox on '{table}' tab to be read-only"
        );
    }
    let inputs = ElementQuery::from_root(window)
        .match_accessible_role(AccessibleRole::TextInput)
        .find_all();
    assert!(
        inputs.is_empty(),
        "expected no editable TextInput elements on '{table}' tab"
    );
}
