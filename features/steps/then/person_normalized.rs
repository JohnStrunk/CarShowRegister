use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("stored text fields shall be trimmed, phone standardized to 10 digits, and company null")]
fn person_normalized(app: &mut AppWorld) {
    let reg = app.last_reg.as_ref().expect("last_reg must be set");
    assert_eq!(reg.person.first_name, "Alan");
    assert_eq!(reg.person.last_name, "Turing");
    assert_eq!(reg.person.street_address, "42 Enigma Rd");
    assert_eq!(reg.person.city, "Bletchley");
    assert_eq!(reg.person.state, "PA");
    assert_eq!(reg.person.zip, "19001");
    assert_eq!(reg.person.phone.as_deref(), Some("2155550199"));
    assert_eq!(reg.person.email.as_deref(), Some("alan@example.com"));
    assert_eq!(reg.vendor_booths[0].company_name, None);
    assert_eq!(reg.vendor_booths[0].description, "Crypto books");
}
