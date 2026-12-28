use rstest_bdd_macros::then;

use car_show_register::person_form::DEFAULT_STATE_INDEX;

use crate::steps::app_world::AppWorld;

#[then("the person dialog shall be visible in Add mode with Florida selected and zeroed fees")]
fn pf_add_opened(app: &AppWorld) {
    let window = app.window();
    assert!(window.get_person_dialog_visible());
    assert_eq!(window.get_person_dialog_title().as_str(), "Add Person");
    assert_eq!(window.get_person_state_index(), DEFAULT_STATE_INDEX as i32);
    assert_eq!(window.get_person_paid().as_str(), "0.00");
    assert_eq!(window.get_person_owed_text().as_str(), "$0.00");
    assert_eq!(window.get_person_due_text().as_str(), "$0.00");
    assert!(!window.get_person_due_overpaid());
}
