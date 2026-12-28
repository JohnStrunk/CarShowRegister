use rstest_bdd_macros::when;

use car_show_register::registration::{
    InitialItems, PersonInput, VehicleInput, add_vehicle, create_person, remove_vehicle,
};

use crate::steps::app_world::AppWorld;

#[when("the organizer registers vehicles across people and removes some vehicles")]
fn reg_remove_vehicles(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let p1 = create_person(
        db,
        &PersonInput {
            first_name: "Car".to_string(),
            last_name: "One".to_string(),
            street_address: "1 Rd".to_string(),
            city: "Boise".to_string(),
            state: "ID".to_string(),
            zip: "83701".to_string(),
            phone: Some("2085550101".to_string()),
            email: Some("one@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1968,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: true,
            }],
            ..InitialItems::default()
        },
    )
    .expect("create p1");

    let v2 = add_vehicle(
        db,
        p1.person.id,
        &VehicleInput {
            year: 1970,
            make: "Dodge".to_string(),
            model: "Challenger".to_string(),
            is_featured: false,
        },
    )
    .expect("add v2");
    remove_vehicle(db, v2.id).expect("remove v2");

    let p2 = create_person(
        db,
        &PersonInput {
            first_name: "Car".to_string(),
            last_name: "Two".to_string(),
            street_address: "2 Rd".to_string(),
            city: "Boise".to_string(),
            state: "ID".to_string(),
            zip: "83701".to_string(),
            phone: Some("2085550102".to_string()),
            email: Some("two@example.com".to_string()),
            is_club_member: true,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1985,
                make: "Chevy".to_string(),
                model: "Camaro".to_string(),
                is_featured: false,
            }],
            ..InitialItems::default()
        },
    )
    .expect("create p2");

    app.car_numbers = vec![
        p1.vehicles[0].car_number,
        v2.car_number,
        p2.vehicles[0].car_number,
    ];
}
