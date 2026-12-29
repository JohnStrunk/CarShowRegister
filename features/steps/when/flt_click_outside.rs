use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks outside the filter dropdown")]
fn flt_click_outside(app: &mut AppWorld) {
    let window = app.window();
    let pos = slint::LogicalPosition::new(8.0, 8.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position: pos });
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position: pos,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: pos,
            button: PointerEventButton::Left,
        });
}
