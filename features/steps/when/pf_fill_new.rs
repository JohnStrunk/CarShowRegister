use rstest_bdd_macros::when;

use car_show_register::person_form::{PersonTextField, VehicleField};

use crate::steps::app_world::AppWorld;

#[when(
    "the organizer fills a valid new person \"{first}\" \"{last}\" with a vehicle and paid \"{paid}\""
)]
fn pf_fill_new(app: &mut AppWorld, first: String, last: String, paid: String) {
    let window = app.window();
    window.invoke_person_text_edited(PersonTextField::FirstName as i32, first.into());
    window.invoke_person_text_edited(PersonTextField::LastName as i32, last.into());
    window.invoke_person_text_edited(
        PersonTextField::StreetAddress as i32,
        "123 Ocean Ave".into(),
    );
    window.invoke_person_text_edited(PersonTextField::City as i32, "Orlando".into());
    window.invoke_person_text_edited(PersonTextField::Zip as i32, "32801".into());
    window.invoke_person_text_edited(PersonTextField::Phone as i32, "(305) 555-0199".into());
    window.invoke_person_phone_blur();
    window.invoke_person_text_edited(
        PersonTextField::Email as i32,
        "elena.rostova@example.com".into(),
    );
    window.invoke_person_text_edited(PersonTextField::FeesPaid as i32, paid.into());
    window.invoke_person_add_vehicle();
    window.invoke_person_vehicle_edited(0, VehicleField::Year as i32, "1968".into());
    window.invoke_person_vehicle_edited(0, VehicleField::Make as i32, "Ford".into());
    window.invoke_person_vehicle_edited(0, VehicleField::Model as i32, "Mustang".into());
}
