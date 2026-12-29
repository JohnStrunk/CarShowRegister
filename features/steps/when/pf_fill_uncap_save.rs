use rstest_bdd_macros::when;

use car_show_register::person_form::{BoothField, PersonTextField, VehicleField};

use crate::steps::app_world::AppWorld;

#[when(
    "the organizer fills uncapitalized person, vehicle, and booth fields and saves without blurring"
)]
fn pf_fill_uncap_save(app: &AppWorld) {
    let window = app.window();
    window.invoke_person_text_edited(PersonTextField::FirstName as i32, "jean-luc".into());
    window.invoke_person_text_edited(PersonTextField::LastName as i32, "de la cruz".into());
    window.invoke_person_text_edited(
        PersonTextField::StreetAddress as i32,
        "123 oak-ridge rd".into(),
    );
    window.invoke_person_text_edited(PersonTextField::City as i32, "bel-air".into());
    window.invoke_person_text_edited(PersonTextField::Zip as i32, "32801".into());
    window.invoke_person_text_edited(PersonTextField::Phone as i32, "3055550199".into());

    window.invoke_person_add_vehicle();
    window.invoke_person_vehicle_edited(0, VehicleField::Year as i32, "1995".into());
    window.invoke_person_vehicle_edited(0, VehicleField::Make as i32, "ford".into());
    window.invoke_person_vehicle_edited(0, VehicleField::Model as i32, "f-150 lightning".into());

    window.invoke_person_add_booth();
    window.invoke_person_booth_edited(0, BoothField::Quantity as i32, "1".into());
    window.invoke_person_booth_edited(0, BoothField::CompanyName as i32, "acme auto-parts".into());
    window.invoke_person_booth_edited(0, BoothField::Description as i32, "parts".into());

    window.invoke_person_save_clicked();
}
