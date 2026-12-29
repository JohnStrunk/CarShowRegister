use car_show_register::registration::{
    InitialItems, Person, PersonInput, PersonRegistration, ShowConfig, ShowInfo, ShowPrices,
    TShirtOrder, TShirtOrderInput, TShirtSize, Vehicle, VehicleInput, VendorBooth,
    VendorBoothInput, add_vehicle, create_person_with_paid, update_show_config,
};
use car_show_register::reports::{
    LocalDateTime, PageSpec, ReportKind, build_report_table, format_show_footer, paginate_report,
    render_report_pdf,
};
use car_show_register::storage::ShowDatabase;
use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use rusqlite::Connection;

use std::path::Path;

pub fn parse_report_datetime(raw: &str) -> LocalDateTime {
    let mut parts = raw.split_whitespace();
    let date_part = parts.next().expect("date part");
    let time_part = parts.next().expect("time part");
    let mut dp = date_part.split('-');
    let year: i32 = dp.next().unwrap().parse().unwrap();
    let month: u8 = dp.next().unwrap().parse().unwrap();
    let day: u8 = dp.next().unwrap().parse().unwrap();
    let mut tp = time_part.split(':');
    let hour: u8 = tp.next().unwrap().parse().unwrap();
    let minute: u8 = tp.next().unwrap().parse().unwrap();
    LocalDateTime {
        year,
        month,
        day,
        hour,
        minute,
    }
}

pub fn seed_reports_sample_db(db_path: &Path) {
    let mut db = ShowDatabase::create_new(db_path).expect("create reports sample db");
    let cfg = ShowConfig {
        info: ShowInfo {
            show_name: Some("Annual Car Show".to_string()),
            start_date: Some("2026-12-28".to_string()),
            end_date: Some("2026-12-28".to_string()),
        },
        prices: ShowPrices {
            member_vehicle_fee_cents: 1500,
            non_member_vehicle_fee_cents: 2500,
            booth_space_fee_cents: 5000,
            tshirt_prices: [
                (TShirtSize::S, 1000),
                (TShirtSize::M, 1200),
                (TShirtSize::L, 1200),
                (TShirtSize::XL, 1400),
                (TShirtSize::XXL, 1600),
                (TShirtSize::XXXL, 1800),
            ]
            .into_iter()
            .collect(),
        },
    };
    update_show_config(&mut db, &cfg).expect("configure prices");

    // 1. Adams, Bob (non-member, cars #1 and #10, 2 booths, shirts M=2, XL=1, paid $40)
    // Owed: 2*25 + 3*50 + 2*12 + 1*14 = 50 + 150 + 24 + 14 = 238. Due = $198.
    let p1 = create_person_with_paid(
        &mut db,
        &PersonInput {
            first_name: "Bob".to_string(),
            last_name: "Adams".to_string(),
            street_address: "100 Main St".to_string(),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62701".to_string(),
            phone: Some("5552223333".to_string()),
            email: Some("bob@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1969,
                make: "Chevy".to_string(),
                model: "Camaro".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![
                VendorBoothInput {
                    quantity: 2,
                    company_name: Some("Bob's Parts".to_string()),
                    description: "Vintage chrome trim and restoration parts".to_string(),
                },
                VendorBoothInput {
                    quantity: 1,
                    company_name: None,
                    description: "Hand tools".to_string(),
                },
            ],
            tshirt_orders: vec![
                TShirtOrderInput {
                    size: TShirtSize::M,
                    quantity: 2,
                },
                TShirtOrderInput {
                    size: TShirtSize::XL,
                    quantity: 1,
                },
            ],
        },
        4000,
    )
    .expect("create Bob");

    // Advance car number to 10 so numeric sorting is exercised.
    db.close().expect("close before bump");
    let conn = Connection::open(db_path).expect("open to bump");
    conn.execute(
        "UPDATE show_settings SET next_car_number = 10 WHERE id = 1",
        [],
    )
    .expect("bump next_car_number");
    drop(conn);
    let mut db = ShowDatabase::open_existing(db_path).expect("reopen after bump");

    add_vehicle(
        &mut db,
        p1.person.id,
        &VehicleInput {
            year: 1970,
            make: "Dodge".to_string(),
            model: "Charger".to_string(),
            is_featured: true,
        },
    )
    .expect("add car #10 to Bob");

    // 2. Adams, Carol (member, car #11, shirts S=1, XXXL=2, paid $100 -> overpaid)
    // Owed: 1*15 + 1*10 + 2*18 = 61. Due = ($39).
    create_person_with_paid(
        &mut db,
        &PersonInput {
            first_name: "Carol".to_string(),
            last_name: "Adams".to_string(),
            street_address: "200 Oak Ave".to_string(),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62702".to_string(),
            phone: None,
            email: Some("carol@example.com".to_string()),
            is_club_member: true,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1957,
                make: "Chevy".to_string(),
                model: "Bel Air".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![],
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
        },
        10000,
    )
    .expect("create Carol");

    // 3. smith, Alice (member, car #12, no booths, no shirts)
    create_person_with_paid(
        &mut db,
        &PersonInput {
            first_name: "Alice".to_string(),
            last_name: "smith".to_string(),
            street_address: "300 Pine Rd".to_string(),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62703".to_string(),
            phone: Some("5551112222".to_string()),
            email: None,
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
        1500,
    )
    .expect("create Alice");

    // 4. Zebra, Zack (non-member, no cars, 1 booth qty 4, no shirts)
    create_person_with_paid(
        &mut db,
        &PersonInput {
            first_name: "Zack".to_string(),
            last_name: "Zebra".to_string(),
            street_address: "400 Elm St".to_string(),
            city: "Springfield".to_string(),
            state: "IL".to_string(),
            zip: "62704".to_string(),
            phone: Some("5554445555".to_string()),
            email: Some("zack@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![],
            vendor_booths: vec![VendorBoothInput {
                quantity: 4,
                company_name: Some("Zack Apparel".to_string()),
                description: "Shirts hats jackets and custom car show memorabilia".to_string(),
            }],
            tshirt_orders: vec![],
        },
        20000,
    )
    .expect("create Zack");

    db.close().expect("close reports sample db");
}

fn arb_person_reg(idx: usize) -> impl Strategy<Value = PersonRegistration> {
    (
        "[A-Za-z]{1,10}",
        "[A-Za-z]{1,10}",
        any::<bool>(),
        proptest::collection::vec(1i64..5000, 0..3),
        proptest::collection::vec(1i64..20, 0..3),
        proptest::collection::vec((0usize..6, 1i64..15), 0..4),
        0i64..50000,
        0i64..50000,
    )
        .prop_map(
            move |(
                first_name,
                last_name,
                is_club_member,
                car_nums,
                booth_qtys,
                shirt_specs,
                fees_due_cents,
                fees_paid_cents,
            )| {
                let person_id = (idx + 1) as i64;
                let vehicles: Vec<Vehicle> = car_nums
                    .into_iter()
                    .enumerate()
                    .map(|(v_i, offset)| Vehicle {
                        id: person_id * 100 + v_i as i64,
                        person_id,
                        car_number: person_id * 1000 + offset,
                        year: 1965 + (v_i as i64),
                        make: "Ford".to_string(),
                        model: "Mustang".to_string(),
                        is_featured: v_i == 0,
                    })
                    .collect();
                let vendor_booths: Vec<VendorBooth> = booth_qtys
                    .into_iter()
                    .enumerate()
                    .map(|(b_i, qty)| VendorBooth {
                        id: person_id * 100 + b_i as i64,
                        person_id,
                        quantity: qty,
                        company_name: if b_i % 2 == 0 {
                            Some("Acme".to_string())
                        } else {
                            None
                        },
                        description: "Long description with multiple words for wrapping"
                            .to_string(),
                    })
                    .collect();
                let mut by_size = [0i64; 6];
                for (s_idx, qty) in shirt_specs {
                    by_size[s_idx] = qty;
                }
                let tshirt_orders: Vec<TShirtOrder> = by_size
                    .into_iter()
                    .enumerate()
                    .filter(|(_, q)| *q > 0)
                    .map(|(s_idx, quantity)| TShirtOrder {
                        person_id,
                        size: TShirtSize::ALL[s_idx],
                        quantity,
                    })
                    .collect();
                let refund_due_cents = (fees_paid_cents - fees_due_cents).max(0);
                PersonRegistration {
                    person: Person {
                        id: person_id,
                        first_name,
                        last_name,
                        street_address: "1 Main St".to_string(),
                        city: "City".to_string(),
                        state: "FL".to_string(),
                        zip: "32000".to_string(),
                        phone: Some("5551234567".to_string()),
                        email: Some("test@example.com".to_string()),
                        is_club_member,
                        fees_paid_cents,
                    },
                    vehicles,
                    vendor_booths,
                    tshirt_orders,
                    fees_due_cents,
                    refund_due_cents,
                }
            },
        )
}

pub fn run_pagination_proptest() -> Vec<String> {
    let mut runner = TestRunner::default();
    let strategy = (
        proptest::collection::vec("[A-Za-z0-9]{1,35}", 1..45),
        0u8..24,
        0u8..60,
        any::<bool>(),
    );
    let mut failures = Vec::new();
    let res = runner.run(&strategy, |(tokens, hour, minute, has_name)| {
        let cfg = ShowConfig {
            info: ShowInfo {
                show_name: has_name.then(|| "Test Show".to_string()),
                start_date: Some("2026-06-01".to_string()),
                end_date: Some("2026-06-02".to_string()),
            },
            prices: ShowPrices::default(),
        };
        let regs: Vec<PersonRegistration> = tokens
            .iter()
            .enumerate()
            .map(|(i, tok)| PersonRegistration {
                person: Person {
                    id: (i + 1) as i64,
                    first_name: "First".to_string(),
                    last_name: format!("Last{i:03}"),
                    street_address: "1 St".to_string(),
                    city: "City".to_string(),
                    state: "FL".to_string(),
                    zip: "32000".to_string(),
                    phone: Some("5550001111".to_string()),
                    email: Some("a@b.com".to_string()),
                    is_club_member: i % 2 == 0,
                    fees_paid_cents: 0,
                },
                vehicles: vec![],
                vendor_booths: vec![VendorBooth {
                    id: (i + 1) as i64,
                    person_id: (i + 1) as i64,
                    quantity: 1,
                    company_name: None,
                    description: tok.clone(),
                }],
                tshirt_orders: vec![],
                fees_due_cents: 0,
                refund_due_cents: 0,
            })
            .collect();
        let dt = LocalDateTime {
            year: 2026,
            month: 6,
            day: 1,
            hour,
            minute,
        };
        let table = build_report_table(ReportKind::RegisteredVendors, &cfg, &regs, dt)
            .expect("non-empty vendor report");
        let paginated = paginate_report(&table, PageSpec::US_LETTER_PORTRAIT);
        let total = paginated.pages.len();
        prop_assert!(total >= 1);
        let expected_left = format_show_footer(&cfg);
        let expected_right = dt.format_report_timestamp();
        let mut seen_tokens = Vec::new();
        for (idx, page) in paginated.pages.iter().enumerate() {
            prop_assert_eq!(page.page_number, idx + 1);
            prop_assert_eq!(page.total_pages, total);
            prop_assert_eq!(&page.title, "Registered Vendors");
            prop_assert_eq!(&page.footer_left, &expected_left);
            prop_assert_eq!(&page.footer_center, &format!("{}/{}", idx + 1, total));
            prop_assert_eq!(&page.footer_right, &expected_right);
            for row in &page.rows {
                if !row.is_totals {
                    seen_tokens.push(row.cells[5].concat());
                }
            }
        }
        prop_assert_eq!(seen_tokens, tokens);
        let pdf = render_report_pdf(&paginated);
        prop_assert!(pdf.starts_with(b"%PDF-1.4\n"));
        Ok(())
    });
    if let Err(err) = res {
        failures.push(err.to_string());
    }
    failures
}

pub fn run_report_kind_proptest(kind: ReportKind) -> Vec<String> {
    let mut runner = TestRunner::default();
    let strategy = (0..12usize).prop_flat_map(|n| (0..n).map(arb_person_reg).collect::<Vec<_>>());
    let mut failures = Vec::new();
    let dt = LocalDateTime {
        year: 2026,
        month: 12,
        day: 28,
        hour: 20,
        minute: 11,
    };
    let res = runner.run(&strategy, |regs| {
        let maybe_table = build_report_table(kind, &ShowConfig::default(), &regs, dt);
        match kind {
            ReportKind::RegisteredOwners => {
                let expected_owners = regs.iter().filter(|r| !r.vehicles.is_empty()).count();
                if expected_owners == 0 {
                    prop_assert!(maybe_table.is_none());
                } else {
                    let t = maybe_table.unwrap();
                    prop_assert_eq!(t.rows.len(), expected_owners);
                    for pair in t.rows.windows(2) {
                        prop_assert!(pair[0][0] <= pair[1][0]);
                    }
                    let total_v: usize = regs.iter().map(|r| r.vehicles.len()).sum();
                    prop_assert_eq!(&t.totals_row[0], &format!("Total ({expected_owners})"));
                    let expected_v = if total_v == 1 {
                        "1 vehicle".to_string()
                    } else {
                        format!("{total_v} vehicles")
                    };
                    prop_assert_eq!(&t.totals_row[4], &expected_v);
                }
            }
            ReportKind::RegisteredVehicles => {
                let expected_v: usize = regs.iter().map(|r| r.vehicles.len()).sum();
                if expected_v == 0 {
                    prop_assert!(maybe_table.is_none());
                } else {
                    let t = maybe_table.unwrap();
                    prop_assert_eq!(t.rows.len(), expected_v);
                    for pair in t.rows.windows(2) {
                        let a: i64 = pair[0][0].parse().unwrap();
                        let b: i64 = pair[1][0].parse().unwrap();
                        prop_assert!(a <= b);
                    }
                }
            }
            ReportKind::RegisteredVendors => {
                let expected_b: usize = regs.iter().map(|r| r.vendor_booths.len()).sum();
                if expected_b == 0 {
                    prop_assert!(maybe_table.is_none());
                } else {
                    let t = maybe_table.unwrap();
                    prop_assert_eq!(t.rows.len(), expected_b);
                    let expected_spaces: i128 = regs
                        .iter()
                        .flat_map(|r| r.vendor_booths.iter())
                        .map(|b| i128::from(b.quantity))
                        .sum();
                    prop_assert_eq!(&t.totals_row[4], &expected_spaces.to_string());
                }
            }
            ReportKind::TShirtsOrdered => {
                let expected_p = regs.iter().filter(|r| !r.tshirt_orders.is_empty()).count();
                if expected_p == 0 {
                    prop_assert!(maybe_table.is_none());
                } else {
                    let t = maybe_table.unwrap();
                    prop_assert_eq!(t.rows.len(), expected_p);
                    for pair in t.rows.windows(2) {
                        prop_assert!(pair[0][0] <= pair[1][0]);
                    }
                }
            }
        }
        Ok(())
    });
    if let Err(err) = res {
        failures.push(err.to_string());
    }
    failures
}
