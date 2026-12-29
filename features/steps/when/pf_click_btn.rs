use rstest_bdd_macros::when;

use crate::steps::app_world::{AppWorld, click_element_center, scroll_person_dialog_to_element};

#[when("the organizer clicks \"{label}\" in the person dialog")]
fn pf_click_btn(app: &AppWorld, label: String) {
    let window = app.window();
    let el = scroll_person_dialog_to_element(window, &label, |_| true);
    click_element_center(window, &el);
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(5));
}
