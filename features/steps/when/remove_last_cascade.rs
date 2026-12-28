use rstest_bdd_macros::when;

use car_show_register::registration::{
    InitialItems, PersonInput, RemoveOutcome, TShirtOrderInput, TShirtSize, VehicleInput,
    VendorBoothInput, create_person, delete_person, remove_tshirt_order,
};

use crate::steps::app_world::AppWorld;

fn make_person(first: &str) -> PersonInput {
    PersonInput {
        first_name: first.to_string(),
        last_name: "Tester".to_string(),
        street_address: "1 Main St".to_string(),
        city: "Denver".to_string(),
        state: "CO".to_string(),
        zip: "80201".to_string(),
        phone: Some("3035550100".to_string()),
        email: Some(format!("{first}@example.com")),
        is_club_member: false,
    }
}

#[when("the organizer removes the last item from a person and deletes another with items")]
fn remove_last_cascade(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let p1 = create_person(
        db,
        &make_person("One"),
        &InitialItems {
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::S,
                quantity: 1,
            }],
            ..InitialItems::default()
        },
    )
    .expect("create p1");

    let outcome = remove_tshirt_order(db, p1.person.id, TShirtSize::S).expect("remove last item");
    assert_eq!(outcome, RemoveOutcome::ItemAndPersonRemoved);

    let p2 = create_person(
        db,
        &make_person("Two"),
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1972,
                make: "Chevy".to_string(),
                model: "Nova".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![VendorBoothInput {
                quantity: 2,
                company_name: None,
                description: "Tools".to_string(),
            }],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::XL,
                quantity: 3,
            }],
        },
    )
    .expect("create p2");

    delete_person(db, p2.person.id).expect("delete p2");
}
