use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use rstest_bdd_macros::then;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::{AppWorld, click_element_center, scroll_person_dialog_to_element};

fn find_input(window: &car_show_register::app::AppWindow, label: &str) -> ElementHandle {
    if window.get_person_dialog_visible() {
        return scroll_person_dialog_to_element(window, label, |h| {
            h.accessible_role() == Some(AccessibleRole::TextInput)
        });
    }
    ElementHandle::find_by_accessible_label(window, label)
        .find(|h| h.accessible_role() == Some(AccessibleRole::TextInput))
        .unwrap_or_else(|| panic!("missing text input '{label}'"))
}

fn click_and_check_right_input(
    window: &car_show_register::app::AppWindow,
    label: &str,
    sample_text: &str,
) {
    let find_input = || find_input(window, label);

    let input = find_input();
    click_element_center(window, &input);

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
    click_and_check_right_input(window, "T-Shirt S Quantity", "12");
    window.invoke_person_cancel_clicked();
}
