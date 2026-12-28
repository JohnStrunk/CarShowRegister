use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::AppWorld;

#[when("the pointer hovers over the \"{label}\" button")]
fn pointer_hovers_button(app: &mut AppWorld, label: String) {
    let window = app.window();
    let handle = ElementHandle::find_by_accessible_label(window, &label)
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .or_else(|| ElementHandle::find_by_accessible_label(window, &label).next())
        .unwrap_or_else(|| panic!("expected interactive button with accessible label '{label}'"));
    let pos = handle.absolute_position();
    let size = handle.size();
    let center = slint::LogicalPosition::new(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: center });
    app.last_hovered_label = Some(label);
}
