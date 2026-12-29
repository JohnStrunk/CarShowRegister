use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};

use crate::steps::app_world::AppWorld;

fn click_element(window: &car_show_register::app::AppWindow, label: &str) {
    let el = ElementHandle::find_by_accessible_label(window, label)
        .find(|h| {
            matches!(
                h.accessible_role(),
                Some(AccessibleRole::Button | AccessibleRole::TextInput)
            )
        })
        .unwrap_or_else(|| panic!("missing element '{label}'"));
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
}

fn type_text(window: &car_show_register::app::AppWindow, text: &str) {
    for ch in text.chars() {
        let s: slint::SharedString = ch.to_string().into();
        window
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: s.clone() });
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: s });
    }
}

fn press_tab(window: &car_show_register::app::AppWindow) {
    let tab: slint::SharedString = Key::Tab.into();
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: tab.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: tab });
}

#[when("the organizer types lowercase vehicle and booth fields and tabs out")]
fn pf_type_cap_blur(app: &AppWorld) {
    let window = app.window();
    let tall = slint::LogicalSize::new(960.0, 960.0);
    window.window().set_size(tall);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: tall });

    click_element(window, "+ Add Vehicle");
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(5));
    // Year -> Make -> Model -> Featured
    type_text(window, "1957");
    press_tab(window);
    type_text(window, "chevy");
    press_tab(window);
    type_text(window, "bel-air");
    press_tab(window);

    click_element(window, "+ Add Booth");
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(5));
    // Qty -> Company -> Description
    press_tab(window);
    type_text(window, "acme auto-parts");
    press_tab(window);
}
