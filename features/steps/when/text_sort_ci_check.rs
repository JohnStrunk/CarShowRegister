use rstest_bdd_macros::when;
use tempfile::TempDir;

use car_show_register::people_table::{PeopleSortColumn, PeopleTableState, PersonRowData};
use car_show_register::registration::{
    InitialItems, Person, PersonInput, PersonRegistration, TShirtOrder, TShirtSize, Vehicle,
    VehicleInput, VendorBooth, VendorBoothInput, create_person, list_people,
};
use car_show_register::storage::ShowDatabase;
use car_show_register::view_tables::{
    OwnerRowData, OwnersSortColumn, OwnersTableState, TShirtRowData, TShirtsTableState,
    VehicleRowData, VehiclesSortColumn, VehiclesTableState, VendorRowData, VendorsSortColumn,
    VendorsTableState,
};

use crate::steps::app_world::AppWorld;

fn make_reg(
    id: i64,
    first: &str,
    last: &str,
    email: Option<&str>,
    vehicle: Option<(i64, i64, &str, &str)>,
    booth: Option<(i64, Option<&str>, &str)>,
    shirt: bool,
) -> PersonRegistration {
    PersonRegistration {
        person: Person {
            id,
            first_name: first.to_string(),
            last_name: last.to_string(),
            street_address: "1 Main St".to_string(),
            city: "Town".to_string(),
            state: "IL".to_string(),
            zip: "60000".to_string(),
            phone: Some("5551112222".to_string()),
            email: email.map(str::to_string),
            is_club_member: false,
            fees_paid_cents: 0,
        },
        vehicles: vehicle
            .into_iter()
            .map(|(vid, car_number, make, model)| Vehicle {
                id: vid,
                person_id: id,
                car_number,
                year: 1970,
                make: make.to_string(),
                model: model.to_string(),
                is_featured: false,
            })
            .collect(),
        vendor_booths: booth
            .into_iter()
            .map(|(bid, company, desc)| VendorBooth {
                id: bid,
                person_id: id,
                quantity: 1,
                company_name: company.map(str::to_string),
                description: desc.to_string(),
            })
            .collect(),
        tshirt_orders: if shirt {
            vec![TShirtOrder {
                person_id: id,
                size: TShirtSize::M,
                quantity: 1,
            }]
        } else {
            Vec::new()
        },
        fees_due_cents: 0,
        refund_due_cents: 0,
    }
}

fn check_eq(failures: &mut Vec<String>, label: &str, got: Vec<i64>, expected: Vec<i64>) {
    if got != expected {
        failures.push(format!("{label}: expected {expected:?}, got {got:?}"));
    }
}

#[when("mixed-case and Unicode text values are sorted across all registration tables")]
fn text_sort_ci_check(app: &mut AppWorld) {
    app.check_count = 0;
    app.prop_failures.clear();

    // Name order (Unicode lowercase codepoint order):
    // 1: adams, Alice  <  2: Adams, Bob  <  3: Adams, bob (tie-break ID 2 < 3)
    // < 6: françois, Zoe  <  4: Élodie, Anna  <  5: élodie, zack
    // (tie-break last name equal -> Anna < zack)
    let regs = vec![
        make_reg(
            6,
            "Zoe",
            "françois",
            Some("zoe@example.com"),
            Some((60, 6, "ford", "mustang")),
            Some((600, Some("zeta"), "wraps")),
            true,
        ),
        make_reg(
            3,
            "bob",
            "Adams",
            Some("Bob@example.com"),
            Some((30, 3, "CHEVY", "CAMARO")),
            Some((300, Some("Alpha"), "parts")),
            true,
        ),
        make_reg(
            5,
            "zack",
            "élodie",
            Some("école@example.com"),
            Some((50, 5, "Élan", "épice")),
            Some((500, Some("écho"), "Édition")),
            true,
        ),
        make_reg(
            2,
            "Bob",
            "Adams",
            Some("alpha@example.com"),
            Some((20, 2, "chevy", "bel air")),
            Some((200, Some("alpha"), "Parts")),
            true,
        ),
        make_reg(
            1,
            "Alice",
            "adams",
            Some("Émile@example.com"),
            Some((10, 1, "audi", "élan")),
            Some((100, Some("Élite"), "audio")),
            true,
        ),
        make_reg(
            4,
            "Anna",
            "Élodie",
            Some("charlie@example.com"),
            Some((40, 4, "Dodge", "charger")),
            Some((400, Some("beta"), "decals")),
            true,
        ),
    ];

    let mut people = PeopleTableState::default();
    people.set_rows(regs.iter().map(PersonRowData::from_registration).collect());
    check_eq(
        &mut app.prop_failures,
        "People Name asc",
        people.rows().iter().map(|r| r.id).collect(),
        vec![1, 2, 3, 6, 4, 5],
    );
    app.check_count += 1;

    people.click_header(PeopleSortColumn::Name);
    check_eq(
        &mut app.prop_failures,
        "People Name desc (equal case-folded ties keep ID asc)",
        people.rows().iter().map(|r| r.id).collect(),
        vec![5, 4, 6, 2, 3, 1],
    );
    app.check_count += 1;

    let mut owners = OwnersTableState::default();
    owners.set_rows(OwnerRowData::from_registrations(&regs));
    check_eq(
        &mut app.prop_failures,
        "Owners Name asc",
        owners.rows().iter().map(|r| r.person_id).collect(),
        vec![1, 2, 3, 6, 4, 5],
    );
    app.check_count += 1;

    owners.click_header(OwnersSortColumn::Email);
    check_eq(
        &mut app.prop_failures,
        "Owners Email asc",
        owners.rows().iter().map(|r| r.person_id).collect(),
        vec![2, 3, 4, 6, 5, 1],
    );
    app.check_count += 1;

    let mut vehicles = VehiclesTableState::default();
    vehicles.set_rows(VehicleRowData::from_registrations(&regs));
    vehicles.click_header(VehiclesSortColumn::Name);
    check_eq(
        &mut app.prop_failures,
        "Vehicles Name asc",
        vehicles.rows().iter().map(|r| r.car_number).collect(),
        vec![1, 2, 3, 6, 4, 5],
    );
    app.check_count += 1;

    vehicles.click_header(VehiclesSortColumn::Make);
    check_eq(
        &mut app.prop_failures,
        "Vehicles Make asc",
        vehicles.rows().iter().map(|r| r.car_number).collect(),
        vec![1, 2, 3, 4, 6, 5],
    );
    app.check_count += 1;

    vehicles.click_header(VehiclesSortColumn::Model);
    check_eq(
        &mut app.prop_failures,
        "Vehicles Model asc",
        vehicles.rows().iter().map(|r| r.car_number).collect(),
        vec![2, 3, 4, 6, 1, 5],
    );
    app.check_count += 1;

    let mut vendors = VendorsTableState::default();
    vendors.set_rows(VendorRowData::from_registrations(&regs));
    check_eq(
        &mut app.prop_failures,
        "Vendors Name asc",
        vendors.rows().iter().map(|r| r.booth_id).collect(),
        vec![100, 200, 300, 600, 400, 500],
    );
    app.check_count += 1;

    vendors.click_header(VendorsSortColumn::Company);
    check_eq(
        &mut app.prop_failures,
        "Vendors Company asc",
        vendors.rows().iter().map(|r| r.booth_id).collect(),
        vec![200, 300, 400, 600, 500, 100],
    );
    app.check_count += 1;

    vendors.click_header(VendorsSortColumn::Description);
    check_eq(
        &mut app.prop_failures,
        "Vendors Description asc",
        vendors.rows().iter().map(|r| r.booth_id).collect(),
        vec![100, 400, 200, 300, 600, 500],
    );
    app.check_count += 1;

    let mut shirts = TShirtsTableState::default();
    shirts.set_rows(TShirtRowData::from_registrations(&regs));
    check_eq(
        &mut app.prop_failures,
        "Shirts Name asc",
        shirts.rows().iter().map(|r| r.person_id).collect(),
        vec![1, 2, 3, 6, 4, 5],
    );
    app.check_count += 1;

    // Also verify registration::list_people uses Unicode case-insensitive order.
    let dir = TempDir::new().expect("temp dir");
    let db_path = dir.path().join("ci-sort.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("create db");
    let mut created_ids = Vec::new();
    for (first, last) in [
        ("Zoe", "françois"),
        ("Bob", "Adams"),
        ("bob", "Adams"),
        ("Alice", "adams"),
        ("zack", "élodie"),
        ("Anna", "Élodie"),
    ] {
        let reg = create_person(
            &mut db,
            &PersonInput {
                first_name: first.to_string(),
                last_name: last.to_string(),
                street_address: "1 Main St".to_string(),
                city: "Town".to_string(),
                state: "IL".to_string(),
                zip: "60000".to_string(),
                phone: Some("5551112222".to_string()),
                email: None,
                is_club_member: false,
            },
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1970,
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![VendorBoothInput {
                    quantity: 1,
                    company_name: None,
                    description: "Parts".to_string(),
                }],
                tshirt_orders: vec![],
            },
        )
        .expect("create person");
        created_ids.push(reg.person.id);
    }
    let listed: Vec<i64> = list_people(&db)
        .expect("list_people")
        .into_iter()
        .map(|r| r.person.id)
        .collect();
    // Created order: [0]=françois Zoe, [1]=Adams Bob, [2]=Adams bob,
    // [3]=adams Alice, [4]=élodie zack, [5]=Élodie Anna.
    let expected_listed = vec![
        created_ids[3],
        created_ids[1],
        created_ids[2],
        created_ids[0],
        created_ids[5],
        created_ids[4],
    ];
    check_eq(
        &mut app.prop_failures,
        "list_people Unicode CI order",
        listed,
        expected_listed,
    );
    app.check_count += 1;
}
