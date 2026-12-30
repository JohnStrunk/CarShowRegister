use rstest_bdd_macros::given;

use car_show_register::registration::{
    InitialItems, PersonInput, ShowPrices, TShirtOrderInput, TShirtSize, VehicleInput,
    VendorBoothInput, create_person, set_fees_paid, update_show_prices,
};
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

fn sample_input(first_name: &str, last_name: &str, is_club_member: bool) -> PersonInput {
    PersonInput {
        first_name: first_name.to_string(),
        last_name: last_name.to_string(),
        street_address: "100 Main St".to_string(),
        city: "Springfield".to_string(),
        state: "IL".to_string(),
        zip: "62701".to_string(),
        phone: Some("5551234567".to_string()),
        email: Some(format!("{first_name}.{last_name}@example.com")),
        is_club_member,
    }
}

fn vehicle(year: i64, make: &str, model: &str) -> VehicleInput {
    VehicleInput {
        year,
        make: make.to_string(),
        model: model.to_string(),
        is_featured: false,
    }
}

#[given("a valid show database with sample registered people exists")]
fn people_db_seeded(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("people-sample.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("failed to create sample people db");

    let mut prices = ShowPrices {
        member_vehicle_fee_cents: 1500,
        non_member_vehicle_fee_cents: 2500,
        booth_space_fee_cents: 5000,
        ..ShowPrices::default()
    };
    prices.tshirt_prices.insert(TShirtSize::M, 2000);
    prices.tshirt_prices.insert(TShirtSize::L, 2200);
    update_show_prices(&mut db, &prices).expect("failed to seed show prices");

    // ID 1: smith, Alice (member, lowercase last name for case-insensitive sort check)
    // 1 car -> owed $15.00, paid $15.00, due $0.00
    let p1 = create_person(
        &mut db,
        &sample_input("Alice", "smith", true),
        &InitialItems {
            vehicles: vec![vehicle(1965, "Ford", "Mustang")],
            ..InitialItems::default()
        },
    )
    .expect("create p1");
    set_fees_paid(&mut db, p1.person.id, 1500).expect("paid p1");

    // ID 2: Adams, Bob (non-member, multiple booth records and shirt lines)
    // 2 cars ($50) + 3 booth spaces ($150) + 2M/1L shirts ($62) -> owed $262.00, paid $100.00, due $162.00
    let p2 = create_person(
        &mut db,
        &sample_input("Bob", "Adams", false),
        &InitialItems {
            vehicles: vec![
                vehicle(1969, "Chevy", "Camaro"),
                vehicle(1970, "Dodge", "Charger"),
            ],
            vendor_booths: vec![
                VendorBoothInput {
                    quantity: 2,
                    company_name: Some("Bob's Parts".to_string()),
                    description: "Parts".to_string(),
                },
                VendorBoothInput {
                    quantity: 1,
                    company_name: None,
                    description: "Tools".to_string(),
                },
            ],
            tshirt_orders: vec![
                TShirtOrderInput {
                    size: TShirtSize::M,
                    quantity: 2,
                },
                TShirtOrderInput {
                    size: TShirtSize::L,
                    quantity: 1,
                },
            ],
        },
    )
    .expect("create p2");
    set_fees_paid(&mut db, p2.person.id, 10000).expect("paid p2");

    // ID 3: Adams, Carol (member, overpaid)
    // 1 car ($15) + 1M shirt ($20) -> owed $35.00, paid $50.00, due ($15.00)
    let p3 = create_person(
        &mut db,
        &sample_input("Carol", "Adams", true),
        &InitialItems {
            vehicles: vec![vehicle(1957, "Chevy", "Bel Air")],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::M,
                quantity: 1,
            }],
            ..InitialItems::default()
        },
    )
    .expect("create p3");
    set_fees_paid(&mut db, p3.person.id, 5000).expect("paid p3");

    // ID 4: Adams, Bob (non-member, duplicate name for ID tie-breaker)
    // 1 car ($25) + 1 booth space ($50) -> owed $75.00, paid $75.00, due $0.00
    let p4 = create_person(
        &mut db,
        &sample_input("Bob", "Adams", false),
        &InitialItems {
            vehicles: vec![vehicle(1967, "Pontiac", "GTO")],
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: None,
                description: "Memorabilia".to_string(),
            }],
            ..InitialItems::default()
        },
    )
    .expect("create p4");
    set_fees_paid(&mut db, p4.person.id, 7500).expect("paid p4");

    // ID 5: Zebra, Zack (non-member, 'smith' < 'Zebra' case-insensitively, multi-digit shirts)
    // 10M shirts ($200) -> owed $200.00, paid $200.00, due $0.00
    let p5 = create_person(
        &mut db,
        &sample_input("Zack", "Zebra", false),
        &InitialItems {
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::M,
                quantity: 10,
            }],
            ..InitialItems::default()
        },
    )
    .expect("create p5");
    set_fees_paid(&mut db, p5.person.id, 20000).expect("paid p5");

    db.close().expect("close sample people db");
    app.expected_prices = Some(prices);
    app.existing_file = Some(db_path);
}
