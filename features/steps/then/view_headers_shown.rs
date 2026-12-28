use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the \"{table}\" table shall display headers \"{headers}\"")]
fn view_headers_shown(app: &AppWorld, table: String, headers: String) {
    let window = app.window();
    let expected: Vec<&str> = headers.split(',').map(str::trim).collect();
    let mut prev_x = f32::NEG_INFINITY;
    for label in expected {
        let el = ElementHandle::find_by_accessible_label(window, label)
            .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("missing '{table}' column header '{label}'"));
        let x = el.absolute_position().x;
        assert!(
            x > prev_x,
            "expected '{table}' header '{label}' (x={x}) to the right of previous (prev_x={prev_x})"
        );
        prev_x = x;
    }
}
