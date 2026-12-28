use rstest_bdd_macros::when;

use car_show_register::person_form::PersonTextField;

use crate::steps::app_world::AppWorld;

#[when("the organizer sets person paid to \"{value}\" and blurs")]
fn pf_paid_blur(app: &mut AppWorld, value: String) {
    let window = app.window();
    window.invoke_person_text_edited(PersonTextField::FeesPaid as i32, value.into());
    window.invoke_person_paid_blur();
}
