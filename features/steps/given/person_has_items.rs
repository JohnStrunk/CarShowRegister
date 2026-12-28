use rstest_bdd_macros::given;

use car_show_register::registration::{
    InitialItems, PersonInput, TShirtOrderInput, TShirtSize, VehicleInput, VendorBoothInput,
    create_person,
};

use crate::steps::app_world::AppWorld;

#[given("a non-member person has one vehicle, one booth, and one t-shirt")]
fn person_has_items(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let reg = create_person(
        db,
        &PersonInput {
            first_name: "Grace".to_string(),
            last_name: "Hopper".to_string(),
            street_address: "100 Main St".to_string(),
            city: "Arlington".to_string(),
            state: "VA".to_string(),
            zip: "22201".to_string(),
            phone: Some("555-234-5678".to_string()),
            email: Some("grace@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1965,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: Some("Compiler Parts".to_string()),
                description: "Auto manuals".to_string(),
            }],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::L,
                quantity: 1,
            }],
        },
    )
    .expect("create_person should succeed");
    app.active_person_id = Some(reg.person.id);
    app.last_reg = Some(reg);
}
