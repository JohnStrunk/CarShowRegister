use rstest_bdd_macros::when;

use car_show_register::registration::{
    InitialItems, PersonInput, TShirtOrderInput, TShirtSize, VendorBoothInput, add_tshirt_order,
    add_vendor_booth, create_person,
};

use crate::steps::app_world::AppWorld;

#[when("the organizer submits invalid booths, invalid shirt quantities, or duplicate sizes")]
fn submit_bad_items(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let person = create_person(
        db,
        &PersonInput {
            first_name: "Item".to_string(),
            last_name: "Check".to_string(),
            street_address: "9 Rd".to_string(),
            city: "Tampa".to_string(),
            state: "FL".to_string(),
            zip: "33601".to_string(),
            phone: Some("8135550100".to_string()),
            email: Some("item@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::L,
                quantity: 1,
            }],
            ..InitialItems::default()
        },
    )
    .expect("create person");

    app.prop_failures.clear();
    app.check_count = 0;

    app.check_count += 1;
    if add_vendor_booth(
        db,
        person.person.id,
        &VendorBoothInput {
            quantity: 0,
            company_name: None,
            description: "Signs".into(),
        },
    )
    .is_ok()
    {
        app.prop_failures.push("zero booth qty succeeded".into());
    }

    app.check_count += 1;
    if add_vendor_booth(
        db,
        person.person.id,
        &VendorBoothInput {
            quantity: 1,
            company_name: None,
            description: "   ".into(),
        },
    )
    .is_ok()
    {
        app.prop_failures.push("blank booth desc succeeded".into());
    }

    app.check_count += 1;
    if add_tshirt_order(
        db,
        person.person.id,
        &TShirtOrderInput {
            size: TShirtSize::M,
            quantity: 0,
        },
    )
    .is_ok()
    {
        app.prop_failures.push("zero shirt qty succeeded".into());
    }

    app.check_count += 1;
    if add_tshirt_order(
        db,
        person.person.id,
        &TShirtOrderInput {
            size: TShirtSize::L,
            quantity: 2,
        },
    )
    .is_ok()
    {
        app.prop_failures
            .push("duplicate shirt size succeeded".into());
    }
}
