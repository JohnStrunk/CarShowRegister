use rstest_bdd_macros::when;

use car_show_register::person_form::PersonTextField;

use crate::steps::app_world::AppWorld;

#[when("the organizer sets person first name to \"{value}\"")]
fn pf_set_first(app: &mut AppWorld, value: String) {
    app.window()
        .invoke_person_text_edited(PersonTextField::FirstName as i32, value.into());
}
