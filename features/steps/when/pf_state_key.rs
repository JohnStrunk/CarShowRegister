use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

use crate::steps::app_world::AppWorld;

#[when("the organizer presses letter \"{letter}\" on the State dropdown")]
fn pf_state_key(app: &AppWorld, letter: String) {
    let window = app.window();
    let el = ElementHandle::find_by_accessible_label(window, "State")
        .next()
        .expect("missing State dropdown");
    let pos = el.absolute_position();
    let size = el.size();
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
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: letter.clone().into(),
    });
    window.window().dispatch_event(WindowEvent::KeyReleased {
        text: letter.into(),
    });
}
