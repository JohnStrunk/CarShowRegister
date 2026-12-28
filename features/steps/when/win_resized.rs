use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::AppWorld;

#[when("the window is resized to {width:u32} by {height:u32}")]
fn win_resized(app: &mut AppWorld, width: u32, height: u32) {
    let size = slint::LogicalSize::new(width as f32, height as f32);
    let win = app.window().window();
    win.set_size(size);
    win.dispatch_event(WindowEvent::Resized { size });
}
