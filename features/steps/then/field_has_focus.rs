use rstest_bdd_macros::then;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, Model};

use crate::steps::app_world::AppWorld;

fn send_key(window: &car_show_register::app::AppWindow, text: &str) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.into() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: text.into() });
}

#[then("the field labeled \"{label}\" shall have focus")]
fn field_has_focus(app: &AppWorld, label: String) {
    let window = app.window();
    match label.as_str() {
        "First Name" => {
            let before = window.get_person_first_name().to_string();
            send_key(window, "Z");
            let after = window.get_person_first_name().to_string();
            assert_eq!(
                after,
                format!("{before}Z"),
                "First Name did not receive focus"
            );
            send_key(window, "\u{8}");
        }
        "Vehicle Year" => {
            let model = window.get_person_vehicles();
            let last = model
                .row_count()
                .checked_sub(1)
                .expect("expected vehicle row");
            let before = model.row_data(last).expect("vehicle row").year.to_string();
            send_key(window, "9");
            let after = model.row_data(last).expect("vehicle row").year.to_string();
            assert_eq!(
                after,
                format!("{before}9"),
                "Vehicle Year did not receive focus"
            );
            send_key(window, "\u{8}");
        }
        "Booth Quantity" => {
            let model = window.get_person_booths();
            let last = model
                .row_count()
                .checked_sub(1)
                .expect("expected booth row");
            let before = model
                .row_data(last)
                .expect("booth row")
                .quantity
                .to_string();
            send_key(window, "2");
            let after = model
                .row_data(last)
                .expect("booth row")
                .quantity
                .to_string();
            assert!(
                after != before && after.contains('2'),
                "Booth Quantity did not receive focus (before={before:?}, after={after:?})"
            );
            send_key(window, "\u{8}");
        }
        other => panic!("unsupported focus assertion field '{other}'"),
    }
}
