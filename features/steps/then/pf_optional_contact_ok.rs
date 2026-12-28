use std::path::Path;

use rstest_bdd_macros::then;

use car_show_register::registration::list_people;
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[then("phone-only and email-only shall persist as nullable fields and missing-both shall fail")]
fn pf_optional_contact_ok(app: &AppWorld) {
    let path = app
        .controller()
        .active_database_path()
        .expect("active database path");
    let db = ShowDatabase::open_existing(Path::new(&path)).expect("reopen db");
    let people = list_people(&db).expect("list people");

    assert!(
        people.iter().all(|r| r.person.last_name != "Contact"),
        "missing-both person must not have been saved"
    );
    let phone_only = people
        .iter()
        .find(|r| r.person.first_name == "Phone" && r.person.last_name == "Only")
        .expect("phone-only person must be saved");
    assert_eq!(phone_only.person.phone.as_deref(), Some("3055550111"));
    assert_eq!(phone_only.person.email, None);

    let email_only = people
        .iter()
        .find(|r| r.person.first_name == "Email" && r.person.last_name == "Only")
        .expect("email-only person must be saved");
    assert_eq!(email_only.person.phone, None);
    assert_eq!(
        email_only.person.email.as_deref(),
        Some("email.only@example.com")
    );
}
