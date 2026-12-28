use rstest_bdd_macros::when;

use car_show_register::person_form::PersonTextField;

use crate::steps::app_world::AppWorld;

#[when("the organizer sets person phone to \"{value}\" and blurs")]
fn pf_phone_blur(app: &mut AppWorld, value: String) {
    let window = app.window();
    window.invoke_person_text_edited(PersonTextField::Phone as i32, value.into());
    window.invoke_person_phone_blur();
}
