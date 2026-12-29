use std::path::Path;

use car_show_register::cards::{
    CardSelection, DO_NOT_JUDGE_TEXT, MEMBER_VEHICLE_TEXT, build_windshield_cards, render_cards_pdf,
};
use car_show_register::registration::{
    InitialItems, PersonInput, ShowInfo, ShowPrices, VehicleInput, create_person,
    update_show_config,
};
use car_show_register::reports::PageSpec;
use car_show_register::storage::ShowDatabase;
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, RngAlgorithm, TestRng, TestRunner};

fn set_show_name(db: &mut ShowDatabase, name: Option<&str>) {
    update_show_config(
        db,
        &car_show_register::registration::ShowConfig {
            info: ShowInfo {
                show_name: name.map(str::to_string),
                start_date: Some("2026-05-15".to_string()),
                end_date: Some("2026-05-15".to_string()),
            },
            prices: ShowPrices::default(),
        },
    )
    .expect("update show config");
}

/// Seeds a database with:
/// - Car 1: member + featured (`Ahlgreen, Rolf`, `1962/Volvo`, `P210`, `Merritt Island, FL`)
/// - Car 2: regular non-member (`Doe, Jane`, `1957/Buick`, `Roadmaster`, `Cocoa, FL`)
/// - Car 3: member only (`Smith, Bob`, `1965/Ford`, `Mustang`, `Titusville, FL`)
/// - Car 4: featured non-member (`Jones, Pat`, `1970/Chevrolet`, `Camaro`, `Melbourne, FL`)
pub fn seed_cards_sample_db(path: &Path) {
    let mut db = ShowDatabase::create_new(path).expect("create cards sample db");
    set_show_name(&mut db, Some("2026 Celebration of Cars"));

    let people = [
        (
            "Rolf",
            "Ahlgreen",
            "Merritt Island",
            "FL",
            true,
            1962,
            "Volvo",
            "P210",
            true,
        ),
        (
            "Jane",
            "Doe",
            "Cocoa",
            "FL",
            false,
            1957,
            "Buick",
            "Roadmaster",
            false,
        ),
        (
            "Bob",
            "Smith",
            "Titusville",
            "FL",
            true,
            1965,
            "Ford",
            "Mustang",
            false,
        ),
        (
            "Pat",
            "Jones",
            "Melbourne",
            "FL",
            false,
            1970,
            "Chevrolet",
            "Camaro",
            true,
        ),
    ];

    for (first, last, city, state, is_member, year, make, model, featured) in people {
        create_person(
            &mut db,
            &PersonInput {
                first_name: first.to_string(),
                last_name: last.to_string(),
                street_address: "100 Main St".to_string(),
                city: city.to_string(),
                state: state.to_string(),
                zip: "32952".to_string(),
                phone: Some("3215550100".to_string()),
                email: None,
                is_club_member: is_member,
            },
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year,
                    make: make.to_string(),
                    model: model.to_string(),
                    is_featured: featured,
                }],
                vendor_booths: vec![],
                tshirt_orders: vec![],
            },
        )
        .expect("seed cards person");
    }
    let _ = db.close();
}

pub fn seed_cards_no_featured_db(path: &Path) {
    let mut db = ShowDatabase::create_new(path).expect("create no-featured db");
    set_show_name(&mut db, Some("Local Show"));
    create_person(
        &mut db,
        &PersonInput {
            first_name: "Alice".to_string(),
            last_name: "Member".to_string(),
            street_address: "10 Oak St".to_string(),
            city: "Cocoa".to_string(),
            state: "FL".to_string(),
            zip: "32922".to_string(),
            phone: Some("3215550101".to_string()),
            email: None,
            is_club_member: true,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1966,
                make: "Ford".to_string(),
                model: "Fairlane".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![],
            tshirt_orders: vec![],
        },
    )
    .expect("seed member");
    let _ = db.close();
}

pub fn seed_cards_no_member_db(path: &Path) {
    let mut db = ShowDatabase::create_new(path).expect("create no-member db");
    set_show_name(&mut db, Some("Local Show"));
    create_person(
        &mut db,
        &PersonInput {
            first_name: "Dan".to_string(),
            last_name: "Guest".to_string(),
            street_address: "20 Elm St".to_string(),
            city: "Rockledge".to_string(),
            state: "FL".to_string(),
            zip: "32955".to_string(),
            phone: Some("3215550102".to_string()),
            email: None,
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1972,
                make: "Pontiac".to_string(),
                model: "GTO".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![],
            tshirt_orders: vec![],
        },
    )
    .expect("seed guest");
    let _ = db.close();
}

pub fn parse_card_selection(label: &str) -> CardSelection {
    CardSelection::ALL
        .into_iter()
        .find(|s| s.label() == label)
        .unwrap_or_else(|| panic!("unknown card selection '{label}'"))
}

pub fn run_cards_selection_proptest() -> Vec<String> {
    use car_show_register::registration::{Person, PersonRegistration, ShowConfig, Vehicle};
    use std::collections::HashSet;

    let mut runner = TestRunner::new_with_rng(
        ProptestConfig {
            cases: 40,
            ..ProptestConfig::default()
        },
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    );
    let strategy = prop::collection::vec(
        (
            any::<bool>(),
            prop::collection::vec((1_i64..500, any::<bool>()), 1..6),
        ),
        0..10,
    );

    let mut failures = Vec::new();
    let res = runner.run(&strategy, |people_spec| {
        let mut regs = Vec::new();
        let mut next_vid = 1_i64;
        for (idx, (is_member, vehicles_spec)) in people_spec.into_iter().enumerate() {
            let pid = (idx + 1) as i64;
            let vehicles = vehicles_spec
                .into_iter()
                .map(|(car_num, is_featured)| {
                    let vid = next_vid;
                    next_vid += 1;
                    Vehicle {
                        id: vid,
                        person_id: pid,
                        car_number: car_num,
                        year: 1968,
                        make: "Ford".to_string(),
                        model: "Mustang".to_string(),
                        is_featured,
                    }
                })
                .collect();
            regs.push(PersonRegistration {
                person: Person {
                    id: pid,
                    first_name: "Test".to_string(),
                    last_name: format!("Owner{pid}"),
                    street_address: "1 Main St".to_string(),
                    city: "Cocoa".to_string(),
                    state: "FL".to_string(),
                    zip: "32922".to_string(),
                    phone: Some("3215550199".to_string()),
                    email: None,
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
        let cfg = ShowConfig::default();
        for sel in CardSelection::ALL {
            let deck = build_windshield_cards(&cfg, &regs, sel);
            let expect_blank = matches!(sel, CardSelection::All | CardSelection::Blank);
            if expect_blank {
                prop_assert!(!deck.cards.is_empty());
                prop_assert!(deck.cards[0].is_blank);
                prop_assert!(!deck.cards[0].show_member_text());
            } else {
                prop_assert!(deck.cards.iter().all(|c| !c.is_blank));
            }
            let vehicle_cards = if expect_blank {
                &deck.cards[1..]
            } else {
                &deck.cards[..]
            };
            let mut seen = HashSet::new();
            let mut prev = None;
            for card in vehicle_cards {
                let car_num = card.car_number.expect("vehicle card has car_number");
                prop_assert!(seen.insert(car_num), "duplicate car_number {car_num}");
                if let Some(p) = prev {
                    prop_assert!(car_num > p, "car numbers not strictly ascending");
                }
                prev = Some(car_num);
                prop_assert_eq!(card.show_member_text(), card.is_member);
            }
        }
        Ok(())
    });
    if let Err(err) = res {
        failures.push(err.to_string());
    }
    failures
}

pub fn run_cards_pdf_proptest() -> Vec<String> {
    use car_show_register::registration::{Person, PersonRegistration, ShowConfig, Vehicle};

    let mut runner = TestRunner::new_with_rng(
        ProptestConfig {
            cases: 25,
            ..ProptestConfig::default()
        },
        TestRng::deterministic_rng(RngAlgorithm::ChaCha),
    );
    let strategy = (
        prop::option::of("[A-Za-z0-9 ()-]{0,60}"),
        prop::collection::vec(
            (
                "[A-Za-z]{1,20}",
                "[A-Za-z]{1,20}",
                any::<bool>(),
                any::<bool>(),
            ),
            0..6,
        ),
    );

    let mut failures = Vec::new();
    let res = runner.run(&strategy, |(show_name, specs)| {
        let cfg = ShowConfig {
            info: ShowInfo {
                show_name: show_name.clone(),
                start_date: None,
                end_date: None,
            },
            prices: ShowPrices::default(),
        };
        let regs: Vec<PersonRegistration> = specs
            .into_iter()
            .enumerate()
            .map(|(i, (first, last, is_member, is_featured))| {
                let id = (i + 1) as i64;
                PersonRegistration {
                    person: Person {
                        id,
                        first_name: first,
                        last_name: last,
                        street_address: "1 Main St".to_string(),
                        city: "Cocoa".to_string(),
                        state: "FL".to_string(),
                        zip: "32922".to_string(),
                        phone: Some("3215550199".to_string()),
                        email: None,
                        is_club_member: is_member,
                        fees_paid_cents: 0,
                    },
                    vehicles: vec![Vehicle {
                        id,
                        person_id: id,
                        car_number: id,
                        year: 1969,
                        make: "Chevy".to_string(),
                        model: "Nova".to_string(),
                        is_featured,
                    }],
                    vendor_booths: vec![],
                    tshirt_orders: vec![],
                    fees_due_cents: 0,
                    refund_due_cents: 0,
                }
            })
            .collect();

        let deck = build_windshield_cards(&cfg, &regs, CardSelection::All);
        prop_assert_eq!(deck.page_spec, PageSpec::US_LETTER_LANDSCAPE);
        let pdf = render_cards_pdf(&deck);
        let pdf_text = String::from_utf8_lossy(&pdf);
        prop_assert!(pdf_text.starts_with("%PDF-1.4\n"));
        let expected_count = format!("/Count {}", deck.cards.len());
        prop_assert!(pdf_text.contains(&expected_count));
        prop_assert!(pdf_text.contains("/MediaBox [0 0 792.00 612.00]"));
        prop_assert!(pdf_text.contains("%%EOF"));

        let any_member = regs.iter().any(|r| r.person.is_club_member);
        if any_member {
            prop_assert!(pdf_text.contains(DO_NOT_JUDGE_TEXT));
            prop_assert!(pdf_text.contains(MEMBER_VEHICLE_TEXT));
        } else {
            prop_assert!(!pdf_text.contains(DO_NOT_JUDGE_TEXT));
            prop_assert!(!pdf_text.contains(MEMBER_VEHICLE_TEXT));
        }
        Ok(())
    });
    if let Err(err) = res {
        failures.push(err.to_string());
    }
    failures
}
