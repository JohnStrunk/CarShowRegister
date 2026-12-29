use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;
use slint::ComponentHandle;
use slint::platform::{PointerEventButton, WindowEvent};

use crate::steps::app_world::AppWorld;

fn scroll_dialog_by(window: &car_show_register::app::AppWindow, delta_y: f32) {
    let size = window
        .window()
        .size()
        .to_logical(window.window().scale_factor());
    let position = slint::LogicalPosition::new(size.width / 2.0, size.height / 2.0);
    window
        .window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    window
        .window()
        .dispatch_event(WindowEvent::PointerScrolled {
            position,
            delta_x: 0.0,
            delta_y,
        });
}

fn find_input(window: &car_show_register::app::AppWindow, label: &str) -> ElementHandle {
    let lookup = || {
        ElementHandle::find_by_accessible_label(window, label)
            .find(|h| h.accessible_role() == Some(AccessibleRole::TextInput))
    };
    if let Some(el) = lookup() {
        return el;
    }
    for delta in [-200.0, -200.0, -200.0, -200.0, 200.0, 200.0, 200.0, 200.0] {
        scroll_dialog_by(window, delta);
        if let Some(el) = lookup() {
            return el;
        }
    }
    panic!("missing text input '{label}'");
}

fn click_and_check_right_input(
    window: &car_show_register::app::AppWindow,
    label: &str,
    sample_text: &str,
) {
    let find_input = || find_input(window, label);

    let input = find_input();
    let pos = input.absolute_position();
    let size = input.size();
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

    let empty_width = find_input().size().width;
    let empty_right = find_input().absolute_position().x + empty_width;
    assert!(
        empty_width < 25.0,
        "right-aligned empty input '{label}' is stretched flush (width={empty_width}px); end-of-line cursor clips outside TextInput bounds"
    );

    for ch in sample_text.chars() {
        let s: slint::SharedString = ch.to_string().into();
        window
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: s.clone() });
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: s });
    }

    let filled = find_input();
    assert_eq!(
        filled.accessible_value().as_deref(),
        Some(sample_text),
        "right-aligned input '{label}' did not receive typed text '{sample_text}'"
    );
    let filled_width = filled.size().width;
    let filled_right = filled.absolute_position().x + filled_width;
    assert!(
        filled_width > empty_width,
        "right-aligned input '{label}' did not expand for '{sample_text}' (empty={empty_width}, filled={filled_width})"
    );
    assert!(
        (filled_right - empty_right).abs() <= 1.0,
        "right-aligned input '{label}' right edge shifted (empty_right={empty_right}, filled_right={filled_right})"
    );
}

#[then("right-aligned inputs shall reserve visible cursor space inside their clipping bounds")]
fn right_cursor_fits(app: &AppWorld) {
    let window = app.window();
    window.set_config_member_fee("".into());
    click_and_check_right_input(window, "Member Vehicle Fee", "25");

    window.invoke_config_reset_clicked();
    window.invoke_request_tab_switch(1);
    let tall = slint::LogicalSize::new(960.0, 960.0);
    window.window().set_size(tall);
    window
        .window()
        .dispatch_event(WindowEvent::Resized { size: tall });
    window.invoke_add_person_clicked();
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(5));
    scroll_dialog_by(window, -400.0);
    click_and_check_right_input(window, "T-Shirt S Quantity", "12");
    window.invoke_person_cancel_clicked();
}
