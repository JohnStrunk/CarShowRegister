use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::then;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::AppWorld;

#[then("typing long text into \"{label}\" shall scroll it horizontally")]
fn text_input_scrolls(app: &AppWorld, label: String) {
    let window = app.window();
    let before = ElementHandle::find_by_accessible_label(window, &label)
        .next()
        .unwrap_or_else(|| panic!("missing field '{label}'"));
    let before_x = before.absolute_position().x;
    let text = "a".repeat(80);
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: text.clone().into(),
    });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: text.into() });
    let after = ElementHandle::find_by_accessible_label(window, &label)
        .next()
        .unwrap_or_else(|| panic!("missing field '{label}' after typing"));
    assert!(
        after.absolute_position().x < before_x,
        "expected '{label}' to scroll left (before_x={before_x}, after_x={})",
        after.absolute_position().x
    );
}
