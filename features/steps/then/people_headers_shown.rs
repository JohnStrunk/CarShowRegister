use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the People table shall display headers \"{headers}\"")]
fn people_headers_shown(app: &AppWorld, headers: String) {
    let window = app.window();
    let expected: Vec<&str> = headers.split(',').map(str::trim).collect();
    let mut prev_x = f32::NEG_INFINITY;
    for header in expected {
        let el = ElementHandle::find_by_accessible_label(window, header)
            .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
            .unwrap_or_else(|| panic!("missing People table header '{header}'"));
        let x = el.absolute_position().x;
        assert!(
            x > prev_x,
            "expected header '{header}' to appear to the right of previous header (x={x}, prev_x={prev_x})"
        );
        prev_x = x;
    }
}
