use rstest_bdd_macros::given;

use car_show_register::registration::{
    InitialItems, PersonInput, TShirtOrderInput, TShirtSize, VehicleInput, VendorBoothInput,
    create_person,
};
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[given("a valid show database with 30 view records exists")]
fn views_many_seeded(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("views-many.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("failed to create many views db");

    for i in 1..=30 {
        let person = PersonInput {
            first_name: format!("First{i:02}"),
            last_name: format!("Last{i:02}"),
            street_address: format!("{i} Show Way"),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62701".to_string(),
            phone: Some(format!("555000{i:04}")),
            email: Some(format!("p{i}@example.com")),
            is_club_member: i % 2 == 0,
        };
        let items = InitialItems {
            vehicles: vec![VehicleInput {
                year: 1950 + i,
                make: "Ford".to_string(),
                model: format!("Model {i}"),
                is_featured: i % 5 == 0,
            }],
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: Some(format!("Co {i}")),
                description: format!("Items {i}"),
            }],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::M,
                quantity: 1,
            }],
        };
        create_person(&mut db, &person, &items).expect("create view person");
    }

    db.close().expect("close many views db");
    app.existing_file = Some(db_path);
}
