use rstest_bdd_macros::given;

use car_show_register::registration::{InitialItems, PersonInput, VehicleInput, create_person};
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[given("a valid show database with 30 registered people exists")]
fn people_many_seeded(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("people-many.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("failed to create many-people db");

    for i in 1..=30 {
        let person = PersonInput {
            first_name: format!("Person{i:02}"),
            last_name: format!("Owner{i:02}"),
            street_address: format!("{i} Main St"),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62701".to_string(),
            phone: Some(format!("555000{i:04}")),
            email: Some(format!("person{i:02}@example.com")),
            is_club_member: i % 2 == 0,
        };
        create_person(
            &mut db,
            &person,
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1965 + (i % 20),
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: false,
                }],
                ..InitialItems::default()
            },
        )
        .expect("failed to seed person");
    }

    db.close().expect("close many-people db");
    app.existing_file = Some(db_path);
}
