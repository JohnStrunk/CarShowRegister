use i_slint_backend_testing::ElementHandle;
use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

use crate::steps::app_world::AppWorld;

fn scroll_and_find(window: &car_show_register::app::AppWindow, label: &str) -> ElementHandle {
    if let Some(el) = ElementHandle::find_by_accessible_label(window, label).next() {
        return el;
    }
    let size = window
        .window()
        .size()
        .to_logical(window.window().scale_factor());
    let position = slint::LogicalPosition::new(size.width / 2.0, size.height / 2.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    for delta in [-200.0, -200.0, -200.0, -200.0, 200.0, 200.0, 200.0, 200.0] {
        window
            .window()
            .dispatch_event(WindowEvent::PointerScrolled {
                position,
                delta_x: 0.0,
                delta_y: delta,
            });
        if let Some(el) = ElementHandle::find_by_accessible_label(window, label).next() {
            return el;
        }
    }
    panic!("missing button '{label}'");
}

#[when("the organizer clicks \"{label}\" in the person dialog")]
fn pf_click_btn(app: &AppWorld, label: String) {
    let window = app.window();
    let el = scroll_and_find(window, &label);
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
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(5));
}
