use rstest_bdd_macros::when;

use car_show_register::person_form::{PersonTextField, VehicleField};

use crate::steps::app_world::AppWorld;

fn fill_common(window: &car_show_register::app::AppWindow, first: &str, last: &str) {
    window.invoke_person_text_edited(PersonTextField::FirstName as i32, first.into());
    window.invoke_person_text_edited(PersonTextField::LastName as i32, last.into());
    window.invoke_person_text_edited(PersonTextField::StreetAddress as i32, "10 Oak St".into());
    window.invoke_person_text_edited(PersonTextField::City as i32, "Miami".into());
    window.invoke_person_text_edited(PersonTextField::Zip as i32, "33101".into());
    window.invoke_person_add_vehicle();
    window.invoke_person_vehicle_edited(0, VehicleField::Year as i32, "1971".into());
    window.invoke_person_vehicle_edited(0, VehicleField::Make as i32, "Dodge".into());
    window.invoke_person_vehicle_edited(0, VehicleField::Model as i32, "Demon".into());
}

#[when(
    "the organizer tests phone-only, email-only, and missing-both contacts in the person dialog"
)]
fn pf_optional_contact(app: &mut AppWorld) {
    let window = app.window();

    // 1. Missing both phone and email is rejected.
    window.invoke_add_person_clicked();
    fill_common(window, "No", "Contact");
    window.invoke_person_save_clicked();
    assert!(window.get_error_modal_visible());
    assert!(window.get_person_phone_invalid());
    assert!(window.get_person_email_invalid());
    assert!(window.get_person_dialog_visible());
    window.invoke_error_modal_dismissed();
    window.invoke_person_cancel_clicked();

    // 2. Phone-only saves with NULL email.
    window.invoke_add_person_clicked();
    fill_common(window, "Phone", "Only");
    window.invoke_person_text_edited(PersonTextField::Phone as i32, "3055550111".into());
    window.invoke_person_phone_blur();
    assert!(!window.get_person_phone_invalid());
    assert!(!window.get_person_email_invalid());
    window.invoke_person_save_clicked();
    assert!(!window.get_error_modal_visible());
    assert!(!window.get_person_dialog_visible());

    // 3. Email-only saves with NULL phone.
    window.invoke_add_person_clicked();
    fill_common(window, "Email", "Only");
    window.invoke_person_text_edited(
        PersonTextField::Email as i32,
        "email.only@example.com".into(),
    );
    assert!(!window.get_person_phone_invalid());
    assert!(!window.get_person_email_invalid());
    window.invoke_person_save_clicked();
    assert!(!window.get_error_modal_visible());
    assert!(!window.get_person_dialog_visible());
}
