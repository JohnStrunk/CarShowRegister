use rstest_bdd_macros::given;
use rusqlite::Connection;

use car_show_register::registration::{
    InitialItems, PersonInput, ShowPrices, TShirtOrderInput, TShirtSize, VehicleInput,
    VendorBoothInput, add_vehicle, create_person_with_paid, update_show_prices,
};
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

fn bump_next_car_number(db_path: &std::path::Path, next: i64) {
    let conn = Connection::open(db_path).expect("open db to bump car number");
    conn.execute(
        "UPDATE show_settings SET next_car_number = ?1 WHERE id = 1",
        [next],
    )
    .expect("advance next_car_number");
}

fn input(
    first_name: &str,
    last_name: &str,
    is_club_member: bool,
    phone: Option<&str>,
    email: Option<&str>,
) -> PersonInput {
    PersonInput {
        first_name: first_name.to_string(),
        last_name: last_name.to_string(),
        street_address: "100 Main St".to_string(),
        city: "Springfield".to_string(),
        state: "IL".to_string(),
        zip: "62701".to_string(),
        phone: phone.map(str::to_string),
        email: email.map(str::to_string),
        is_club_member,
    }
}

fn vehicle(year: i64, make: &str, model: &str, is_featured: bool) -> VehicleInput {
    VehicleInput {
        year,
        make: make.to_string(),
        model: model.to_string(),
        is_featured,
    }
}

#[given("a valid show database with sample view records exists")]
fn views_db_seeded(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("views-sample.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("failed to create sample views db");

    update_show_prices(
        &mut db,
        &ShowPrices {
            member_vehicle_fee_cents: 1500,
            non_member_vehicle_fee_cents: 2500,
            booth_space_fee_cents: 5000,
            tshirt_prices: TShirtSize::ALL.into_iter().map(|s| (s, 2000)).collect(),
        },
    )
    .expect("configure sample view prices");

    // ID 1: smith, Alice -> car #1 (featured)
    create_person_with_paid(
        &mut db,
        &input(
            "Alice",
            "smith",
            true,
            Some("5551112222"),
            Some("alice@example.com"),
        ),
        &InitialItems {
            vehicles: vec![vehicle(1965, "Ford", "Mustang", true)],
            ..InitialItems::default()
        },
        1500,
    )
    .expect("create p1");

    // ID 2: Adams, Bob -> car #2 (not featured) + later car #12 (featured),
    // 2 booth records (qty 2 w/ company, qty 1 w/o company), shirts M=2, L=1. Email is NULL.
    // Owed: 2*25 + 3*50 + 3*20 = $260; paid $90 => due $170.
    let p2 = create_person_with_paid(
        &mut db,
        &input("Bob", "Adams", false, Some("5552223333"), None),
        &InitialItems {
            vehicles: vec![vehicle(1969, "Chevy", "Camaro", false)],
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
        9000,
    )
    .expect("create p2");

    // Advance next_car_number to 10 so numeric vs lexicographic sort is exercised.
    db.close().expect("close before bump 10");
    bump_next_car_number(&db_path, 10);
    let mut db = ShowDatabase::open_existing(&db_path).expect("reopen after bump 10");

    // ID 3: Adams, Carol -> car #10 (not featured), shirts S=1, XXXL=2. Phone is NULL.
    // Owed: 1*15 + 3*20 = $75; paid $90 => due ($15).
    create_person_with_paid(
        &mut db,
        &input("Carol", "Adams", true, None, Some("carol@example.com")),
        &InitialItems {
            vehicles: vec![vehicle(1957, "Chevy", "Bel Air", false)],
            tshirt_orders: vec![
                TShirtOrderInput {
                    size: TShirtSize::S,
                    quantity: 1,
                },
                TShirtOrderInput {
                    size: TShirtSize::XXXL,
                    quantity: 2,
                },
            ],
            ..InitialItems::default()
        },
        9000,
    )
    .expect("create p3");

    // Advance next_car_number to 12 and give Bob Adams a second featured vehicle.
    db.close().expect("close before bump 12");
    bump_next_car_number(&db_path, 12);
    let mut db = ShowDatabase::open_existing(&db_path).expect("reopen after bump 12");
    add_vehicle(
        &mut db,
        p2.person.id,
        &vehicle(1970, "Dodge", "Charger", true),
    )
    .expect("add car #12 to p2");

    // ID 4: Zebra, Zack -> no cars, booth #3 (qty 10, "Zack Co", "Apparel"), shirts M=10, XL=1.
    // Owed: 10*50 + 11*20 = $720; paid $720 => due $0.
    create_person_with_paid(
        &mut db,
        &input(
            "Zack",
            "Zebra",
            false,
            Some("5554445555"),
            Some("zack@example.com"),
        ),
        &InitialItems {
            vehicles: vec![],
            vendor_booths: vec![VendorBoothInput {
                quantity: 10,
                company_name: Some("Zack Co".to_string()),
                description: "Apparel".to_string(),
            }],
            tshirt_orders: vec![
                TShirtOrderInput {
                    size: TShirtSize::M,
                    quantity: 10,
                },
                TShirtOrderInput {
                    size: TShirtSize::XL,
                    quantity: 1,
                },
            ],
        },
        72000,
    )
    .expect("create p4");

    // ID 5: Adams, Bob -> no cars, booth #4 (qty 1, NULL company, "Memorabilia")
    create_person_with_paid(
        &mut db,
        &input(
            "Bob",
            "Adams",
            false,
            Some("5555556666"),
            Some("bob2@example.com"),
        ),
        &InitialItems {
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: None,
                description: "Memorabilia".to_string(),
            }],
            ..InitialItems::default()
        },
        5000,
    )
    .expect("create p5");

    db.close().expect("close sample views db");
    app.existing_file = Some(db_path);
}
