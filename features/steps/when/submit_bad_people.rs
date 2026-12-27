use rstest_bdd_macros::when;

use car_show_register::registration::{
    InitialItems, PersonInput, TShirtOrderInput, TShirtSize, create_person,
};

use crate::steps::app_world::AppWorld;

fn valid_person() -> PersonInput {
    PersonInput {
        first_name: "Ada".to_string(),
        last_name: "Lovelace".to_string(),
        street_address: "10 Way".to_string(),
        city: "Austin".to_string(),
        state: "TX".to_string(),
        zip: "78701".to_string(),
        phone: "5125550101".to_string(),
        email: "ada@example.com".to_string(),
        is_club_member: false,
    }
}

#[when("the organizer submits invalid person inputs or zero items")]
fn submit_bad_people(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let one_shirt = InitialItems {
        tshirt_orders: vec![TShirtOrderInput {
            size: TShirtSize::M,
            quantity: 1,
        }],
        ..InitialItems::default()
    };

    let mut blank_first = valid_person();
    blank_first.first_name = "   ".to_string();
    let mut short_phone = valid_person();
    short_phone.phone = "512-555-010".to_string();
    let mut alpha_phone = valid_person();
    alpha_phone.phone = "512-ABC-0101".to_string();
    let mut blank_email = valid_person();
    blank_email.email = "".to_string();

    let cases = [
        ("zero items", valid_person(), InitialItems::default()),
        ("blank first name", blank_first, one_shirt.clone()),
        ("short phone", short_phone, one_shirt.clone()),
        ("alpha phone", alpha_phone, one_shirt.clone()),
        ("blank email", blank_email, one_shirt),
    ];

    app.prop_failures.clear();
    app.check_count = 0;
    for (label, person, items) in cases {
        app.check_count += 1;
        if create_person(db, &person, &items).is_ok() {
            app.prop_failures
                .push(format!("{label} unexpectedly succeeded"));
        }
    }
}
