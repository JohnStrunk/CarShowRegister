use rstest_bdd_macros::given;

use car_show_register::registration::{
    InitialItems, PersonInput, VendorBoothInput, create_person_with_paid,
};
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[given("a valid show database with vendor records with and without phones exists")]
fn vendors_phone_db(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("vendors-phone-sample.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("create vendors phone db");

    create_person_with_paid(
        &mut db,
        &PersonInput {
            first_name: "Alice".to_string(),
            last_name: "Alpha".to_string(),
            street_address: "100 Main St".to_string(),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62701".to_string(),
            phone: Some("5551112222".to_string()),
            email: None,
            is_club_member: false,
        },
        &InitialItems {
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: Some("Alpha Goods".to_string()),
                description: "Parts".to_string(),
            }],
            ..InitialItems::default()
        },
        0,
    )
    .expect("create vendor with phone");

    create_person_with_paid(
        &mut db,
        &PersonInput {
            first_name: "Bob".to_string(),
            last_name: "Beta".to_string(),
            street_address: "200 Oak St".to_string(),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62701".to_string(),
            phone: None,
            email: Some("bob@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vendor_booths: vec![VendorBoothInput {
                quantity: 2,
                company_name: None,
                description: "Crafts".to_string(),
            }],
            ..InitialItems::default()
        },
        0,
    )
    .expect("create vendor without phone");

    db.close().expect("close vendors phone db");
    app.existing_file = Some(db_path);
}
