use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::AppWorld;

#[when("the organizer requests closing the application window")]
fn req_win_close(app: &mut AppWorld) {
    app.window()
        .window()
        .dispatch_event(WindowEvent::CloseRequested);
}
