use car_show_register::csv_export::build_vehicles_csv;
use car_show_register::csv_import::{
    CsvImportSession, ImportPersonData, commit_csv_import, parse_vehicles_csv, people_match,
};
use car_show_register::registration::{Person, PersonRegistration, Vehicle};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, RngAlgorithm, TestRng, TestRunner};

pub fn clean_import_csv() -> &'static str {
    concat!(
        "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
        "Taylor,Grace,(321) 555-0144,12 Harbor Rd,Cocoa,Florida,32922,grace@example.com,Ford,1967,Mustang,X\r\n",
        "Taylor,Grace,3215550144,12 Harbor Rd,Cocoa,FL,32922,grace@example.com,Chevrolet,1970,Chevelle,yes\r\n",
    )
}

pub fn conflicting_import_csv() -> &'static str {
    concat!(
        "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
        "Smith,Bob,3215550100,999 New Address Ln,Cocoa,FL,32922,bob.new@example.com,Buick,1957,Roadmaster,X\r\n",
    )
}

pub fn header_only_import_csv() -> &'static str {
    "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n"
}

pub fn flexible_headers_csv() -> &'static str {
    concat!(
        "\u{feff}Notes,member,MODEL,year,MAKE,email,zip code,STATE,city,ADDRESS,phone number,first name,last name\r\n",
        "VIP,x,Mustang,1965,Ford,,32922,Florida,Cocoa,1 Main St,(321) 555-0100,Alice,Adams\r\n",
        "ok,YES,Camaro,1969,Chevy,bob@example.com,32922,FL,Cocoa,2 Oak Ave,,Bob,Baker\r\n",
        "ok,true,GTO,1970,Pontiac,c@example.com,32922,tx,Austin,3 Pine Rd,512.555.0199,Cara,Clark\r\n",
        "ok,,Nova,1972,Chevy,d@example.com,32922,FL,Cocoa,4 Elm St,,Dan,Davis\r\n",
        "ok,false,Charger,1968,Dodge,e@example.com,32922,FL,Cocoa,5 Ash Ln,,Eve,Evans\r\n",
    )
}

pub fn run_csv_import_roundtrip_proptest() -> Vec<String> {
    let mut runner = TestRunner::new_with_rng(
        ProptestConfig {
            cases: 40,
            ..ProptestConfig::default()
        },
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    );

    let text_strat = "[A-Za-z][A-Za-z0-9 ,\"'-]{0,14}";
    let phone_strat = "[0-9]{10}";
    let email_strat = "[a-z]{1,8}@[a-z]{1,6}\\.com";
    let state_strat = prop_oneof![
        Just("Florida".to_string()),
        Just("FL".to_string()),
        Just("Texas".to_string()),
        Just("New York".to_string()),
    ];
    let vehicle_strat = (1900_i64..=2030, text_strat, text_strat, any::<bool>());
    let person_strat = (
        text_strat,
        text_strat,
        text_strat,
        text_strat,
        state_strat,
        "[0-9]{5}",
        prop_oneof![
            phone_strat.prop_map(|p| (Some(p), None)),
            email_strat.prop_map(|e| (None, Some(e))),
            (phone_strat, email_strat).prop_map(|(p, e)| (Some(p), Some(e))),
        ],
        any::<bool>(),
        prop::collection::vec(vehicle_strat, 1..3),
    );

    let mut failures = Vec::new();
    let res = runner.run(&prop::collection::vec(person_strat, 0..6), |specs| {
        let mut regs = Vec::new();
        let mut next_car = 1_i64;
        let mut expected_vehicles = 0_usize;

        for (i, (first, last, addr, city, state, zip, (phone, email), is_member, vehicles_spec)) in
            specs.into_iter().enumerate()
        {
            let pid = (i + 1) as i64;
            let vehicles: Vec<Vehicle> = vehicles_spec
                .into_iter()
                .map(|(year, make, model, is_featured)| {
                    let car_number = next_car;
                    next_car += 1;
                    Vehicle {
                        id: car_number,
                        person_id: pid,
                        car_number,
                        year,
                        make,
                        model,
                        is_featured,
                    }
                })
                .collect();
            expected_vehicles += vehicles.len();
            regs.push(PersonRegistration {
                person: Person {
                    id: pid,
                    first_name: first.trim().to_string(),
                    last_name: last.trim().to_string(),
                    street_address: addr.trim().to_string(),
                    city: city.trim().to_string(),
                    state,
                    zip,
                    phone,
                    email,
                    is_club_member: is_member,
                    fees_paid_cents: 0,
                },
                vehicles,
                vendor_booths: vec![],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            });
        }

        let (csv, exported) = build_vehicles_csv(&regs);
        prop_assert_eq!(exported, expected_vehicles);
        let parsed = parse_vehicles_csv(&csv).map_err(|e| TestCaseError::fail(e.to_string()))?;
        prop_assert_eq!(parsed.len(), expected_vehicles);
        Ok(())
    });

    if let Err(err) = res {
        failures.push(err.to_string());
    }
    failures
}

pub fn run_pass1_person_proptest() -> Vec<String> {
    let mut runner = TestRunner::new_with_rng(
        ProptestConfig {
            cases: 40,
            ..ProptestConfig::default()
        },
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    );

    let name_strat = "[A-Za-z]{2,10}";
    let mut failures = Vec::new();
    let res = runner.run(
        &(name_strat, name_strat, "[0-9]{10}", "[a-z]{3,8}@example\\.com"),
        |(first, last, phone, email)| {
            let db_reg = PersonRegistration {
                person: Person {
                    id: 1,
                    first_name: first.clone(),
                    last_name: last.clone(),
                    street_address: "100 Main St".to_string(),
                    city: "Cocoa".to_string(),
                    state: "Florida".to_string(),
                    zip: "32922".to_string(),
                    phone: Some(phone.clone()),
                    email: None,
                    is_club_member: true,
                    fees_paid_cents: 0,
                },
                vehicles: vec![Vehicle {
                    id: 1,
                    person_id: 1,
                    car_number: 1,
                    year: 1965,
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: false,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            };

            let incoming_data = ImportPersonData {
                first_name: first.to_uppercase(),
                last_name: last.to_lowercase(),
                street_address: "100 main st".to_string(),
                city: "cocoa".to_string(),
                state: "FL".to_string(),
                zip: "32922".to_string(),
                phone: None,
                email: Some(email.clone()),
                is_club_member: true,
            };
            let existing_data = ImportPersonData {
                first_name: db_reg.person.first_name.clone(),
                last_name: db_reg.person.last_name.clone(),
                street_address: db_reg.person.street_address.clone(),
                city: db_reg.person.city.clone(),
                state: db_reg.person.state.clone(),
                zip: db_reg.person.zip.clone(),
                phone: db_reg.person.phone.clone(),
                email: db_reg.person.email.clone(),
                is_club_member: db_reg.person.is_club_member,
            };
            prop_assert!(people_match(&existing_data, &incoming_data));

            let csv = format!(
                "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n\
                 {},{},,100 main st,cocoa,FL,32922,{},Ford,1965,Mustang,X\r\n",
                incoming_data.last_name, incoming_data.first_name, email
            );
            let rows = parse_vehicles_csv(&csv).map_err(|e| TestCaseError::fail(e.to_string()))?;
            let session = CsvImportSession::new(rows, vec![db_reg]);
            prop_assert!(session.is_complete(), "expected silent merge without conflict");
            let plan = session.into_plan().map_err(|e| TestCaseError::fail(e.to_string()))?;
            prop_assert_eq!(plan.person_updates.len(), 1);
            prop_assert_eq!(plan.person_updates[0].data.email.as_deref(), Some(email.as_str()));
            prop_assert_eq!(plan.person_updates[0].data.phone.as_deref(), Some(phone.as_str()));
            Ok(())
        },
    );

    if let Err(err) = res {
        failures.push(err.to_string());
    }
    failures
}

pub fn round_trip_db(path: &std::path::Path) -> car_show_register::csv_import::CsvImportSummary {
    let mut db =
        car_show_register::storage::ShowDatabase::open_existing(path).expect("open seeded db");
    let regs = car_show_register::registration::list_people(&db).expect("list people");
    let (csv, _) = build_vehicles_csv(&regs);
    let rows = parse_vehicles_csv(&csv).expect("parse exported");
    let session = CsvImportSession::new(rows, regs);
    assert!(session.is_complete(), "round-trip must be conflict-free");
    let summary = commit_csv_import(&mut db, &session.into_plan().expect("plan")).expect("commit");
    let _ = db.close();
    summary
}
