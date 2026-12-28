use rstest_bdd_macros::when;

use car_show_register::registration::{
    InitialItems, PersonInput, TShirtOrderInput, TShirtSize, VehicleInput, VendorBoothInput,
    create_person,
};

use crate::steps::app_world::AppWorld;

#[when("the organizer registers a person with a vehicle, two booths, and two shirt sizes")]
fn reg_mixed_items(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let reg = create_person(
        db,
        &PersonInput {
            first_name: "Mix".to_string(),
            last_name: "Vendor".to_string(),
            street_address: "5 Show Ln".to_string(),
            city: "Salem".to_string(),
            state: "OR".to_string(),
            zip: "97301".to_string(),
            phone: Some("5035550199".to_string()),
            email: Some("mix@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1957,
                make: "Chevy".to_string(),
                model: "Bel Air".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![
                VendorBoothInput {
                    quantity: 2,
                    company_name: Some("Chrome Shop".to_string()),
                    description: "Polished trim".to_string(),
                },
                VendorBoothInput {
                    quantity: 1,
                    company_name: None,
                    description: "Swap meet parts".to_string(),
                },
            ],
            tshirt_orders: vec![
                TShirtOrderInput {
                    size: TShirtSize::S,
                    quantity: 1,
                },
                TShirtOrderInput {
                    size: TShirtSize::XXL,
                    quantity: 2,
                },
            ],
        },
    )
    .expect("create mixed person");
    app.active_person_id = Some(reg.person.id);
    app.last_reg = Some(reg);
}
