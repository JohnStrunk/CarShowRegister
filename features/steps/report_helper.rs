use car_show_register::people_table::{SortDirection, format_due_usd};
use car_show_register::registration::{
    InitialItems, Person, PersonInput, PersonRegistration, ShowConfig, ShowInfo, ShowPrices,
    TShirtOrder, TShirtOrderInput, TShirtSize, Vehicle, VehicleInput, VendorBooth,
    VendorBoothInput, add_vehicle, create_person_with_paid, update_show_config,
};
use car_show_register::reports::{
    LocalDateTime, PageSpec, PaginatedReport, ReportKind, ReportSort, TITLE_BLOCK_HEIGHT_PT,
    build_report_table, build_report_table_sorted, format_show_footer, paginate_report,
    render_report_pdf, row_fill_rgb,
};
use car_show_register::storage::ShowDatabase;
use car_show_register::view_tables::{
    OwnersSortColumn, TShirtsSortColumn, VehiclesSortColumn, VendorsSortColumn,
};
use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use rusqlite::Connection;

use std::collections::BTreeSet;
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
                    seen_tokens.push(row.cells[4].concat());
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

fn ci_name_le(a: &str, b: &str) -> bool {
    let (a_last, a_first) = a.split_once(", ").unwrap_or((a, ""));
    let (b_last, b_first) = b.split_once(", ").unwrap_or((b, ""));
    (a_last.to_lowercase(), a_first.to_lowercase())
        <= (b_last.to_lowercase(), b_first.to_lowercase())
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
                        prop_assert!(ci_name_le(&pair[0][0], &pair[1][0]));
                    }
                    let total_v: usize = regs.iter().map(|r| r.vehicles.len()).sum();
                    prop_assert_eq!(&t.totals_row[0], &format!("Total ({expected_owners})"));
                    let expected_v = if total_v == 1 {
                        "1 vehicle".to_string()
                    } else {
                        format!("{total_v} vehicles")
                    };
                    prop_assert_eq!(&t.totals_row[4], &expected_v);
                    let expected_due: i128 = regs
                        .iter()
                        .filter(|r| !r.vehicles.is_empty())
                        .map(|r| {
                            i128::from(r.fees_due_cents) - i128::from(r.person.fees_paid_cents)
                        })
                        .sum();
                    prop_assert_eq!(&t.totals_row[5], &format_due_usd(expected_due));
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
                    let expected_featured: usize = regs
                        .iter()
                        .flat_map(|r| r.vehicles.iter())
                        .filter(|v| v.is_featured)
                        .count();
                    let expected_member: usize = regs
                        .iter()
                        .filter(|r| r.person.is_club_member)
                        .map(|r| r.vehicles.len())
                        .sum();
                    prop_assert_eq!(&t.totals_row[5], &expected_featured.to_string());
                    prop_assert_eq!(&t.totals_row[6], &expected_member.to_string());
                }
            }
            ReportKind::RegisteredVendors => {
                let expected_b: usize = regs.iter().map(|r| r.vendor_booths.len()).sum();
                if expected_b == 0 {
                    prop_assert!(maybe_table.is_none());
                } else {
                    let t = maybe_table.unwrap();
                    prop_assert_eq!(t.rows.len(), expected_b);
                    for pair in t.rows.windows(2) {
                        prop_assert!(ci_name_le(&pair[0][0], &pair[1][0]));
                    }
                    let expected_spaces: i128 = regs
                        .iter()
                        .flat_map(|r| r.vendor_booths.iter())
                        .map(|b| i128::from(b.quantity))
                        .sum();
                    prop_assert_eq!(&t.totals_row[3], &expected_spaces.to_string());
                    let mut seen_people = BTreeSet::new();
                    let expected_due: i128 = regs
                        .iter()
                        .filter(|r| !r.vendor_booths.is_empty())
                        .filter(|r| seen_people.insert(r.person.id))
                        .map(|r| {
                            i128::from(r.fees_due_cents) - i128::from(r.person.fees_paid_cents)
                        })
                        .sum();
                    prop_assert_eq!(&t.totals_row[5], &format_due_usd(expected_due));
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
                        prop_assert!(ci_name_le(&pair[0][0], &pair[1][0]));
                    }
                    let mut size_totals = [0_i128; 6];
                    for r in &regs {
                        for o in &r.tshirt_orders {
                            if let Some(idx) = TShirtSize::ALL.iter().position(|&s| s == o.size) {
                                size_totals[idx] += i128::from(o.quantity);
                            }
                        }
                    }
                    for (i, sum) in size_totals.into_iter().enumerate() {
                        let expected = if sum == 0 {
                            "-".to_string()
                        } else {
                            sum.to_string()
                        };
                        prop_assert_eq!(&t.totals_row[2 + i], &expected);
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

#[derive(Debug, Clone, PartialEq)]
struct PdfFillRect {
    rgb: [f32; 3],
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn extract_pdf_page_streams(pdf: &[u8]) -> Result<Vec<String>, String> {
    let text = String::from_utf8_lossy(pdf);
    let mut streams = Vec::new();
    let mut rest = text.as_ref();
    while let Some(start) = rest.find("stream\n") {
        let body = &rest[start + "stream\n".len()..];
        let end = body
            .find("endstream")
            .ok_or_else(|| "unterminated PDF stream".to_string())?;
        streams.push(body[..end].to_string());
        rest = &body[end + "endstream".len()..];
    }
    Ok(streams)
}

fn parse_fill_rects(stream: &str) -> Vec<PdfFillRect> {
    let mut rects = Vec::new();
    for line in stream.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() == 10
            && tokens[3] == "rg"
            && tokens[8] == "re"
            && tokens[9] == "f"
            && let (Ok(r), Ok(g), Ok(b), Ok(x), Ok(y), Ok(w), Ok(h)) = (
                tokens[0].parse::<f32>(),
                tokens[1].parse::<f32>(),
                tokens[2].parse::<f32>(),
                tokens[4].parse::<f32>(),
                tokens[5].parse::<f32>(),
                tokens[6].parse::<f32>(),
                tokens[7].parse::<f32>(),
            )
        {
            rects.push(PdfFillRect {
                rgb: [r, g, b],
                x,
                y,
                w,
                h,
            });
        }
    }
    rects
}

fn parse_text_fonts(stream: &str) -> Vec<(f32, String)> {
    let mut items = Vec::new();
    for line in stream.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        // Pattern: BT /F2 8.00 Tf x y Td (...) Tj ET
        if tokens.len() >= 8
            && tokens[0] == "BT"
            && tokens[3] == "Tf"
            && tokens[6] == "Td"
            && let Ok(y) = tokens[5].parse::<f32>()
        {
            items.push((y, tokens[1].to_string()));
        }
    }
    items
}

fn approx_eq(a: f32, b: f32) -> bool {
    (a - b).abs() <= 0.02
}

pub fn verify_report_row_shading_model(report: &PaginatedReport) -> Result<(), String> {
    const HEADER_TOTALS: (u8, u8, u8) = (235, 235, 235);
    const ALT_DATA: (u8, u8, u8) = (242, 242, 242);

    for page in &report.pages {
        for (row_idx, row) in page.rows.iter().enumerate() {
            let expected = if row.is_totals {
                Some(HEADER_TOTALS)
            } else if row_idx % 2 == 1 {
                Some(ALT_DATA)
            } else {
                None
            };
            let actual = row_fill_rgb(row_idx, row.is_totals);
            if actual != expected {
                return Err(format!(
                    "page {} row {} (is_totals={}): expected fill {:?}, got {:?}",
                    page.page_number, row_idx, row.is_totals, expected, actual
                ));
            }
        }
    }
    Ok(())
}

pub fn verify_pdf_row_shading(report: &PaginatedReport) -> Result<(), String> {
    const HEADER_TOTALS_PDF: [f32; 3] = [0.92, 0.92, 0.92];
    const ALT_DATA_PDF: [f32; 3] = [0.95, 0.95, 0.95];

    let pdf = render_report_pdf(report);
    let streams = extract_pdf_page_streams(&pdf)?;
    if streams.len() != report.pages.len() {
        return Err(format!(
            "expected {} PDF page streams, got {}",
            report.pages.len(),
            streams.len()
        ));
    }

    let spec = report.page_spec;
    let left = spec.margin_pt;
    let top = spec.height_pt - spec.margin_pt;
    let header_top = top - TITLE_BLOCK_HEIGHT_PT;

    for (page, stream) in report.pages.iter().zip(streams.iter()) {
        let table_width: f32 = page.columns.iter().map(|c| c.width_pt).sum();
        let header_bottom = header_top - page.header_height_pt;

        let mut expected_rects = vec![PdfFillRect {
            rgb: HEADER_TOTALS_PDF,
            x: left,
            y: header_bottom,
            w: table_width,
            h: page.header_height_pt,
        }];

        let mut cursor_y = header_bottom;
        let mut totals_band = None;
        for (row_idx, row) in page.rows.iter().enumerate() {
            let row_bottom = cursor_y - row.height_pt;
            if row.is_totals {
                expected_rects.push(PdfFillRect {
                    rgb: HEADER_TOTALS_PDF,
                    x: left,
                    y: row_bottom,
                    w: table_width,
                    h: row.height_pt,
                });
                totals_band = Some((row_bottom, cursor_y));
            } else if row_idx % 2 == 1 {
                expected_rects.push(PdfFillRect {
                    rgb: ALT_DATA_PDF,
                    x: left,
                    y: row_bottom,
                    w: table_width,
                    h: row.height_pt,
                });
            }
            cursor_y = row_bottom;
        }

        let actual_rects = parse_fill_rects(stream);
        if actual_rects.len() != expected_rects.len() {
            return Err(format!(
                "page {}: expected {} fill rects, got {} ({actual_rects:?})",
                page.page_number,
                expected_rects.len(),
                actual_rects.len()
            ));
        }

        for (i, (actual, expected)) in actual_rects.iter().zip(expected_rects.iter()).enumerate() {
            let color_ok = actual
                .rgb
                .iter()
                .zip(expected.rgb.iter())
                .all(|(a, b)| approx_eq(*a, *b));
            let geom_ok = approx_eq(actual.x, expected.x)
                && approx_eq(actual.y, expected.y)
                && approx_eq(actual.w, expected.w)
                && approx_eq(actual.h, expected.h);
            if !color_ok || !geom_ok {
                return Err(format!(
                    "page {} rect {i}: expected {expected:?}, got {actual:?}",
                    page.page_number
                ));
            }
        }

        let text_fonts = parse_text_fonts(stream);
        let header_fonts: Vec<&String> = text_fonts
            .iter()
            .filter(|(y, _)| *y >= header_bottom && *y <= header_top)
            .map(|(_, f)| f)
            .collect();
        if header_fonts.is_empty() || header_fonts.iter().any(|f| f.as_str() != "/F2") {
            return Err(format!(
                "page {}: expected bold /F2 for all header text, got {header_fonts:?}",
                page.page_number
            ));
        }

        if let Some((t_bottom, t_top)) = totals_band {
            let totals_fonts: Vec<&String> = text_fonts
                .iter()
                .filter(|(y, _)| *y >= t_bottom && *y <= t_top)
                .map(|(_, f)| f)
                .collect();
            if totals_fonts.is_empty() || totals_fonts.iter().any(|f| f.as_str() != "/F2") {
                return Err(format!(
                    "page {}: expected bold /F2 for all totals text, got {totals_fonts:?}",
                    page.page_number
                ));
            }
        }
    }

    Ok(())
}

pub fn run_row_shading_proptest() -> Vec<String> {
    let mut runner = TestRunner::default();
    let strategy = (
        0..4usize,
        (1..55usize).prop_flat_map(|n| (0..n).map(arb_person_reg).collect::<Vec<_>>()),
    );
    let mut failures = Vec::new();
    let dt = LocalDateTime {
        year: 2026,
        month: 12,
        day: 28,
        hour: 20,
        minute: 11,
    };
    let res = runner.run(&strategy, |(kind_idx, regs)| {
        let kind = ReportKind::ALL[kind_idx];
        if let Some(table) = build_report_table(kind, &ShowConfig::default(), &regs, dt) {
            let paginated = paginate_report(&table, PageSpec::US_LETTER_PORTRAIT);
            if let Err(err) = verify_report_row_shading_model(&paginated) {
                prop_assert!(false, "{err}");
            }
            if let Err(err) = verify_pdf_row_shading(&paginated) {
                prop_assert!(false, "{err}");
            }
        }
        Ok(())
    });
    if let Err(err) = res {
        failures.push(err.to_string());
    }
    failures
}

pub fn verify_page_sort_arrow(
    report: &PaginatedReport,
    column_label: &str,
    expected_arrow: &str,
) -> Result<(), String> {
    let other_arrow = if expected_arrow == "▲" {
        "▼"
    } else {
        "▲"
    };
    for page in &report.pages {
        let mut matched_col = false;
        for (col, lines) in page.columns.iter().zip(page.wrapped_headers.iter()) {
            let joined = lines.join(" ");
            if col.label == column_label {
                matched_col = true;
                if !joined.contains(expected_arrow) || joined.contains(other_arrow) {
                    return Err(format!(
                        "page {} column '{}' header '{}' expected arrow '{}'",
                        page.page_number, col.label, joined, expected_arrow
                    ));
                }
            } else if joined.contains(expected_arrow) || joined.contains(other_arrow) {
                return Err(format!(
                    "page {} non-sorted column '{}' unexpectedly contained arrow in '{}'",
                    page.page_number, col.label, joined
                ));
            }
        }
        if !matched_col {
            return Err(format!(
                "page {} did not contain column '{}'",
                page.page_number, column_label
            ));
        }
    }
    Ok(())
}

pub fn run_sort_indicator_proptest() -> Vec<String> {
    let regs = vec![
        PersonRegistration {
            person: Person {
                id: 1,
                first_name: "Alice".to_string(),
                last_name: "Adams".to_string(),
                street_address: "1 Main St".to_string(),
                city: "Town".to_string(),
                state: "IL".to_string(),
                zip: "60000".to_string(),
                phone: Some("5551112222".to_string()),
                email: Some("alice@example.com".to_string()),
                is_club_member: true,
                fees_paid_cents: 1500,
            },
            vehicles: vec![Vehicle {
                id: 1,
                person_id: 1,
                car_number: 1,
                year: 1965,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![VendorBooth {
                id: 1,
                person_id: 1,
                quantity: 2,
                company_name: Some("Acme".to_string()),
                description: "Parts".to_string(),
            }],
            tshirt_orders: vec![TShirtOrder {
                person_id: 1,
                size: TShirtSize::M,
                quantity: 2,
            }],
            fees_due_cents: 10000,
            refund_due_cents: 0,
        },
        PersonRegistration {
            person: Person {
                id: 2,
                first_name: "Bob".to_string(),
                last_name: "Brown".to_string(),
                street_address: "2 Oak St".to_string(),
                city: "Town".to_string(),
                state: "IL".to_string(),
                zip: "60000".to_string(),
                phone: Some("5553334444".to_string()),
                email: Some("bob@example.com".to_string()),
                is_club_member: false,
                fees_paid_cents: 5000,
            },
            vehicles: vec![Vehicle {
                id: 2,
                person_id: 2,
                car_number: 2,
                year: 1970,
                make: "Chevy".to_string(),
                model: "Camaro".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![VendorBooth {
                id: 2,
                person_id: 2,
                quantity: 1,
                company_name: None,
                description: "Tools".to_string(),
            }],
            tshirt_orders: vec![TShirtOrder {
                person_id: 2,
                size: TShirtSize::L,
                quantity: 1,
            }],
            fees_due_cents: 2500,
            refund_due_cents: 2500,
        },
    ];
    let dt = LocalDateTime {
        year: 2026,
        month: 12,
        day: 28,
        hour: 20,
        minute: 11,
    };
    let mut failures = Vec::new();
    let mut all_sorts: Vec<(ReportSort, &'static str, SortDirection)> = Vec::new();
    for dir in [SortDirection::Ascending, SortDirection::Descending] {
        for c in OwnersSortColumn::ALL {
            all_sorts.push((ReportSort::Owners(c, dir), c.label(), dir));
        }
        for c in VehiclesSortColumn::ALL {
            all_sorts.push((ReportSort::Vehicles(c, dir), c.label(), dir));
        }
        for c in VendorsSortColumn::ALL {
            all_sorts.push((ReportSort::Vendors(c, dir), c.label(), dir));
        }
        for c in TShirtsSortColumn::ALL {
            all_sorts.push((ReportSort::Shirts(c, dir), c.label(), dir));
        }
    }

    for (sort, col_label, dir) in all_sorts {
        let Some(table) = build_report_table_sorted(&ShowConfig::default(), &regs, dt, sort) else {
            failures.push(format!("empty report for {sort:?}"));
            continue;
        };
        let paginated = paginate_report(&table, PageSpec::US_LETTER_PORTRAIT);
        if let Err(err) = verify_page_sort_arrow(&paginated, col_label, dir.arrow()) {
            failures.push(format!("{sort:?}: {err}"));
        }
        let pdf = render_report_pdf(&paginated);
        if !pdf.starts_with(b"%PDF-1.4\n") {
            failures.push(format!("{sort:?}: invalid PDF header"));
        }
        let streams = match extract_pdf_page_streams(&pdf) {
            Ok(s) => s,
            Err(err) => {
                failures.push(format!("{sort:?}: {err}"));
                continue;
            }
        };
        for (idx, stream) in streams.iter().enumerate() {
            if stream.contains("(?)") || stream.contains('?') {
                failures.push(format!(
                    "{sort:?} page {}: PDF stream contains '?' replacement character",
                    idx + 1
                ));
            }
        }
    }
    failures
}
