use rstest_bdd_macros::when;

use car_show_register::registration::{InitialItems, PersonInput, VendorBoothInput, create_person};

use crate::steps::app_world::AppWorld;

#[when("the organizer creates a person with padded text, formatted phone, and blank company")]
fn create_padded_person(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let reg = create_person(
        db,
        &PersonInput {
            first_name: "  Alan  ".to_string(),
            last_name: "  Turing\t".to_string(),
            street_address: "  42 Enigma Rd ".to_string(),
            city: "  Bletchley  ".to_string(),
            state: "  PA  ".to_string(),
            zip: "  19001  ".to_string(),
            phone: Some(" (215).555-0199 ".to_string()),
            email: Some("  alan@example.com  ".to_string()),
            is_club_member: true,
        },
        &InitialItems {
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: Some("   ".to_string()),
                description: "  Crypto books  ".to_string(),
            }],
            ..InitialItems::default()
        },
    )
    .expect("create_person should succeed");
    app.active_person_id = Some(reg.person.id);
    app.last_reg = Some(reg);
}
