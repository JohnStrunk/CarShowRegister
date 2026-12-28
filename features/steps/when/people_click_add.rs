use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks the \"Add Person...\" button")]
fn people_click_add(app: &mut AppWorld) {
    let window = app.window();
    let handle = ElementHandle::find_by_accessible_label(window, "Add Person...")
        .next()
        .expect("expected 'Add Person...' button");
    let pos = handle.absolute_position();
    let size = handle.size();
    let center = slint::LogicalPosition::new(pos.x + size.width / 2.0, pos.y + size.height / 2.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: center });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: center,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: center,
            button: PointerEventButton::Left,
        });
}
