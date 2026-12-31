use std::path::Path;

use car_show_register::csv_export::{
    VEHICLES_CSV_HEADERS, build_vehicles_csv, ensure_csv_extension,
};
use car_show_register::people_table::cmp_text_ci;
use car_show_register::registration::{
    InitialItems, Person, PersonInput, PersonRegistration, TShirtOrderInput, TShirtSize, Vehicle,
    VehicleInput, VendorBoothInput, create_person,
};
use car_show_register::storage::ShowDatabase;
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, RngAlgorithm, TestRng, TestRunner};

/// Seeds a database for registered vehicle CSV export tests:
/// - `Smith, Bob` (member, 2 vehicles, phone only, no email, full state name `"Florida"`)
/// - `adams, clara` (non-member, 1 vehicle, email only, no phone, comma & quote in address/model)
/// - `Adams, Aaron` (member, 1 vehicle, both phone and email, `"TX"`)
/// - `Zed, Nora` (non-member, 0 vehicles — booth + shirt only, must be excluded)
///
/// Expected sorted row order:
/// 1. `Adams, Aaron` — 1965 Ford Mustang (member: X)
/// 2. `adams, clara` — 1969 Chevrolet `Camaro "SS", Coupe` (member: blank)
/// 3. `Smith, Bob` — 1957 Buick Roadmaster (car 1, member: X)
/// 4. `Smith, Bob` — 1970 Pontiac GTO (car 2, member: X)
pub fn seed_csv_export_db(path: &Path) {
    let mut db = ShowDatabase::create_new(path).expect("create csv export sample db");

    create_person(
        &mut db,
        &PersonInput {
            first_name: "Bob".to_string(),
            last_name: "Smith".to_string(),
            street_address: "100 Main St".to_string(),
            city: "Cocoa".to_string(),
            state: "Florida".to_string(),
            zip: "32922".to_string(),
            phone: Some("(321) 555-0100".to_string()),
            email: None,
            is_club_member: true,
        },
        &InitialItems {
            vehicles: vec![
                VehicleInput {
                    year: 1957,
                    make: "Buick".to_string(),
                    model: "Roadmaster".to_string(),
                    is_featured: false,
                },
                VehicleInput {
                    year: 1970,
                    make: "Pontiac".to_string(),
                    model: "GTO".to_string(),
                    is_featured: true,
                },
            ],
            vendor_booths: vec![],
            tshirt_orders: vec![],
        },
    )
    .expect("seed Bob Smith");

    create_person(
        &mut db,
        &PersonInput {
            first_name: "clara".to_string(),
            last_name: "adams".to_string(),
            street_address: "200 Oak Ave, Apt 4".to_string(),
            city: "Merritt Island".to_string(),
            state: "FL".to_string(),
            zip: "32952".to_string(),
            phone: None,
            email: Some("clara@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1969,
                make: "Chevrolet".to_string(),
                model: "Camaro \"SS\", Coupe".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![],
            tshirt_orders: vec![],
        },
    )
    .expect("seed clara adams");

    create_person(
        &mut db,
        &PersonInput {
            first_name: "Aaron".to_string(),
            last_name: "Adams".to_string(),
            street_address: "300 Pine Rd".to_string(),
            city: "Austin".to_string(),
            state: "TX".to_string(),
            zip: "73301".to_string(),
            phone: Some("512-555-0199".to_string()),
            email: Some("aaron@example.com".to_string()),
            is_club_member: true,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1965,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![],
            tshirt_orders: vec![],
        },
    )
    .expect("seed Aaron Adams");

    create_person(
        &mut db,
        &PersonInput {
            first_name: "Nora".to_string(),
            last_name: "Zed".to_string(),
            street_address: "400 Bay Blvd".to_string(),
            city: "Titusville".to_string(),
            state: "FL".to_string(),
            zip: "32780".to_string(),
            phone: Some("3215550177".to_string()),
            email: Some("nora@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![],
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: Some("Nora's Crafts".to_string()),
                description: "Handmade signs".to_string(),
            }],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::M,
                quantity: 2,
            }],
        },
    )
    .expect("seed Nora Zed");

    let _ = db.close();
}

pub fn seed_non_vehicle_db(path: &Path) {
    let mut db = ShowDatabase::create_new(path).expect("create non-vehicle db");
    create_person(
        &mut db,
        &PersonInput {
            first_name: "Sam".to_string(),
            last_name: "Vendor".to_string(),
            street_address: "50 Market St".to_string(),
            city: "Cocoa".to_string(),
            state: "FL".to_string(),
            zip: "32922".to_string(),
            phone: Some("3215550155".to_string()),
            email: None,
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![],
            vendor_booths: vec![VendorBoothInput {
                quantity: 2,
                company_name: Some("Parts Co".to_string()),
                description: "Vintage parts".to_string(),
            }],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::L,
                quantity: 1,
            }],
        },
    )
    .expect("seed vendor-only person");
    let _ = db.close();
}

/// Parses an RFC 4180 CSV string into rows of unescaped fields.
pub fn parse_rfc4180_csv(input: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;
    let mut field_started = false;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else {
            match ch {
                '"' if !field_started => {
                    in_quotes = true;
                    field_started = true;
                }
                '"' => return Err("unexpected quote inside unquoted field".to_string()),
                ',' => {
                    row.push(std::mem::take(&mut field));
                    field_started = false;
                }
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                    field_started = false;
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                    field_started = false;
                }
                other => {
                    field.push(other);
                    field_started = true;
                }
            }
        }
    }

    if in_quotes {
        return Err("unterminated quoted field".to_string());
    }
    if field_started || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

pub fn expected_seeded_csv_rows() -> Vec<Vec<&'static str>> {
    vec![
        VEHICLES_CSV_HEADERS.to_vec(),
        vec![
            "Adams",
            "Aaron",
            "5125550199",
            "300 Pine Rd",
            "Austin",
            "TX",
            "73301",
            "aaron@example.com",
            "Ford",
            "1965",
            "Mustang",
            "X",
        ],
        vec![
            "adams",
            "clara",
            "",
            "200 Oak Ave, Apt 4",
            "Merritt Island",
            "FL",
            "32952",
            "clara@example.com",
            "Chevrolet",
            "1969",
            "Camaro \"SS\", Coupe",
            "",
        ],
        vec![
            "Smith",
            "Bob",
            "3215550100",
            "100 Main St",
            "Cocoa",
            "FL",
            "32922",
            "",
            "Buick",
            "1957",
            "Roadmaster",
            "X",
        ],
        vec![
            "Smith",
            "Bob",
            "3215550100",
            "100 Main St",
            "Cocoa",
            "FL",
            "32922",
            "",
            "Pontiac",
            "1970",
            "GTO",
            "X",
        ],
    ]
}

pub fn assert_csv_matches_seeded(path: &Path) {
    let raw = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("failed to read exported CSV at {}: {e}", path.display()));
    assert!(raw.is_ascii() || raw.chars().count() > 0);
    let parsed = parse_rfc4180_csv(&raw).expect("exported CSV must be valid RFC 4180");
    let expected: Vec<Vec<String>> = expected_seeded_csv_rows()
        .into_iter()
        .map(|row| row.into_iter().map(str::to_string).collect())
        .collect();
    assert_eq!(parsed, expected, "exported CSV rows mismatch:\nraw:\n{raw}");
}

pub fn run_csv_export_proptest() -> Vec<String> {
    let mut runner = TestRunner::new_with_rng(
        ProptestConfig {
            cases: 50,
            ..ProptestConfig::default()
        },
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    );

    let text_strat = "[A-Za-z0-9 ,\"'-]{1,20}";
    let phone_strat = prop::option::of("[0-9]{10}");
    let email_strat = prop::option::of("[a-z]{1,8}@[a-z]{1,6}\\.com");
    let state_strat = prop_oneof![
        Just("Florida".to_string()),
        Just("FL".to_string()),
        Just("Texas".to_string()),
        Just("New York".to_string()),
        Just("District of Columbia".to_string()),
        Just("ca".to_string()),
    ];
    let vehicle_strat = (1900_i64..=2030, text_strat, text_strat, any::<bool>());
    let person_strat = (
        text_strat,
        text_strat,
        text_strat,
        text_strat,
        state_strat,
        "[0-9]{5}",
        phone_strat,
        email_strat,
        any::<bool>(),
        prop::collection::vec(vehicle_strat, 0..4),
    );

    let mut failures = Vec::new();
    let res = runner.run(&prop::collection::vec(person_strat, 0..8), |specs| {
        let mut regs = Vec::new();
        let mut next_car = 1_i64;
        let mut expected_count = 0_usize;

        for (i, (first, last, addr, city, state, zip, phone, email, is_member, vehicles_spec)) in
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
            expected_count += vehicles.len();
            regs.push(PersonRegistration {
                person: Person {
                    id: pid,
                    first_name: first,
                    last_name: last,
                    street_address: addr,
                    city,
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

        let (csv, count) = build_vehicles_csv(&regs);
        prop_assert_eq!(count, expected_count);
        let parsed = parse_rfc4180_csv(&csv).map_err(TestCaseError::fail)?;
        prop_assert_eq!(parsed.len(), 1 + expected_count);
        prop_assert_eq!(
            parsed[0].iter().map(String::as_str).collect::<Vec<_>>(),
            VEHICLES_CSV_HEADERS.to_vec()
        );

        let mut prev_name: Option<(&str, &str)> = None;
        for row in &parsed[1..] {
            prop_assert_eq!(row.len(), 12);
            // State is 2 uppercase letters
            prop_assert_eq!(row[5].len(), 2);
            prop_assert!(row[5].bytes().all(|b| b.is_ascii_uppercase()));
            // Member is "X" or ""
            prop_assert!(row[11].is_empty() || row[11] == "X");
            // Phone is empty or 10 ASCII digits
            prop_assert!(
                row[2].is_empty()
                    || (row[2].len() == 10 && row[2].bytes().all(|b| b.is_ascii_digit()))
            );
            // Alphabetical by Last Name, First Name (case-insensitive)
            let curr = (row[0].as_str(), row[1].as_str());
            if let Some(prev) = prev_name {
                let ord = cmp_text_ci(prev.0, curr.0).then_with(|| cmp_text_ci(prev.1, curr.1));
                prop_assert!(ord.is_le(), "rows out of order: {prev:?} > {curr:?}");
            }
            prev_name = Some(curr);
        }

        // Extension preservation invariant
        let with_dot = ensure_csv_extension(Path::new("show.2026"));
        prop_assert_eq!(with_dot, Path::new("show.2026.csv"));
        let already_csv = ensure_csv_extension(Path::new("show.CSV"));
        prop_assert_eq!(already_csv, Path::new("show.CSV"));

        Ok(())
    });

    if let Err(err) = res {
        failures.push(err.to_string());
    }
    failures
}
