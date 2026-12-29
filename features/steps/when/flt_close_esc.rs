use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

use crate::steps::app_world::AppWorld;

#[when("the organizer closes the filter dropdown with Escape")]
fn flt_close_esc(app: &mut AppWorld) {
    let window = app.window();
    let esc: slint::SharedString = Key::Escape.into();
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: esc.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: esc });
}
