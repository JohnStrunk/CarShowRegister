use rstest_bdd_macros::when;
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::steps::app_world::{AppWorld, click_element_center, scroll_person_dialog_to_element};

#[when("the organizer presses letter \"{letter}\" on the State dropdown")]
fn pf_state_key(app: &AppWorld, letter: String) {
    let window = app.window();
    let el = scroll_person_dialog_to_element(window, "State", |_| true);
    click_element_center(window, &el);
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: letter.clone().into(),
    });
    window.window().dispatch_event(WindowEvent::KeyReleased {
        text: letter.into(),
    });
}
