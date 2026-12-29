use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::AppWorld;

#[when("the organizer hovers over the \"{table}\" filter icon for \"{column}\"")]
fn flt_hover_icon(app: &mut AppWorld, table: String, column: String) {
    let window = app.window();
    let label = format!("Filter {column}");
    let handle = ElementHandle::find_by_accessible_label(window, &label)
        .find(|h| h.accessible_role() == Some(AccessibleRole::Button))
        .unwrap_or_else(|| panic!("expected filter icon '{label}' on '{table}'"));
    let pos = handle.absolute_position();
    let size = handle.size();
    let center = slint::LogicalPosition::new(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
    window.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(0.0, 0.0),
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: center });
    app.last_hovered_label = Some(label);
}
