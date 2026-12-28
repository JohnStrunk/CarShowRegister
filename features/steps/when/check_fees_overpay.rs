use rstest_bdd_macros::when;

use car_show_register::registration::{
    InitialItems, PersonInput, ShowPrices, TShirtOrderInput, TShirtSize, VehicleInput,
    VendorBoothInput, create_person, set_fees_paid, update_person, update_show_prices,
};

use crate::steps::app_world::AppWorld;

#[when("show prices are set and member and non-member fees are checked with overpayment")]
fn check_fees_overpay(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let mut prices = ShowPrices {
        member_vehicle_fee_cents: 0,
        non_member_vehicle_fee_cents: 2500,
        booth_space_fee_cents: 4000,
        ..ShowPrices::default()
    };
    prices.tshirt_prices.insert(TShirtSize::M, 1500);
    update_show_prices(db, &prices).expect("set prices");

    let input = PersonInput {
        first_name: "Fee".to_string(),
        last_name: "Check".to_string(),
        street_address: "3 St".to_string(),
        city: "Madison".to_string(),
        state: "WI".to_string(),
        zip: "53701".to_string(),
        phone: Some("6085550100".to_string()),
        email: Some("fee@example.com".to_string()),
        is_club_member: false,
    };
    let reg = create_person(
        db,
        &input,
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1969,
                make: "Chevy".into(),
                model: "Camaro".into(),
                is_featured: false,
            }],
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: None,
                description: "Decals".into(),
            }],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::M,
                quantity: 2,
            }],
        },
    )
    .expect("create person");
    assert_eq!(reg.fees_due_cents, 2500 + 4000 + 3000);

    let mut member_input = input.clone();
    member_input.is_club_member = true;
    let member_reg = update_person(db, reg.person.id, &member_input).expect("toggle member");
    assert_eq!(member_reg.fees_due_cents, 4000 + 3000);

    let paid_reg = set_fees_paid(db, reg.person.id, 10000).expect("set paid");
    assert_eq!(paid_reg.refund_due_cents, 3000);

    app.prop_failures.clear();
    if set_fees_paid(db, reg.person.id, -1).is_ok() {
        app.prop_failures
            .push("negative fees_paid succeeded".into());
    }
    app.last_reg = Some(paid_reg);
}
