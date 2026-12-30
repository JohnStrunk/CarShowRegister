use std::cmp::Ordering;

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use car_show_register::people_table::SortDirection;
use car_show_register::person_form::format_phone_dashes;
use car_show_register::registration::{
    Person, PersonRegistration, TShirtOrder, TShirtSize, Vehicle, VendorBooth,
};
use car_show_register::view_tables::{
    OwnerRowData, OwnersSortColumn, OwnersTableState, TShirtRowData, TShirtsSortColumn,
    TShirtsTableState, VehicleRowData, VehiclesSortColumn, VehiclesTableState, VendorRowData,
    VendorsSortColumn, VendorsTableState,
};

use crate::steps::app_world::AppWorld;

#[when("random view tables are formatted and sorted")]
fn view_prop_run(app: &mut AppWorld) {
    app.check_count = 0;
    app.prop_failures.clear();

    let mut runner = TestRunner::new(Config::with_cases(24));
    let phone_strat = proptest::option::of("[0-9]{10}");
    let opt_text = proptest::option::of("[A-Za-z0-9]{1,8}");
    let car_strat = proptest::collection::vec((1i64..500, 1920i64..2027, any::<bool>()), 0..4);
    let booth_strat = proptest::collection::vec((1i64..20, opt_text.clone()), 0..3);
    let shirt_strat = proptest::collection::vec((0usize..6, 1i64..25), 0..4);
    let person_strat = (
        "[A-Za-z]{1,5}",
        "[A-Za-z]{1,5}",
        any::<bool>(),
        phone_strat,
        opt_text,
        car_strat,
        booth_strat,
        shirt_strat,
    );
    let show_strat = proptest::collection::vec(person_strat, 0..10);

    for _ in 0..24 {
        let raw_people = show_strat
            .new_tree(&mut runner)
            .expect("generate show")
            .current();
        let mut next_car = 1i64;
        let mut next_vid = 1i64;
        let mut next_bid = 1i64;
        let mut regs = Vec::new();
        for (idx, (first, last, member, phone, email, cars, booths, shirts)) in
            raw_people.into_iter().enumerate()
        {
            let pid = idx as i64 + 1;
            let vehicles: Vec<Vehicle> = cars
                .into_iter()
                .map(|(gap, year, featured)| {
                    let car_number = next_car + (gap % 5);
                    next_car = car_number + 1;
                    let vid = next_vid;
                    next_vid += 1;
                    Vehicle {
                        id: vid,
                        person_id: pid,
                        car_number,
                        year,
                        make: format!("Make{vid}"),
                        model: format!("Model{vid}"),
                        is_featured: featured,
                    }
                })
                .collect();
            let vendor_booths: Vec<VendorBooth> = booths
                .into_iter()
                .map(|(qty, company)| {
                    let bid = next_bid;
                    next_bid += 1;
                    VendorBooth {
                        id: bid,
                        person_id: pid,
                        quantity: qty,
                        company_name: company,
                        description: format!("Desc{bid}"),
                    }
                })
                .collect();
            let mut seen_sizes = [false; 6];
            let tshirt_orders: Vec<TShirtOrder> = shirts
                .into_iter()
                .filter_map(|(sidx, qty)| {
                    if seen_sizes[sidx] {
                        None
                    } else {
                        seen_sizes[sidx] = true;
                        Some(TShirtOrder {
                            person_id: pid,
                            size: TShirtSize::ALL[sidx],
                            quantity: qty,
                        })
                    }
                })
                .collect();
            regs.push(PersonRegistration {
                person: Person {
                    id: pid,
                    first_name: first,
                    last_name: last,
                    street_address: "1 St".to_string(),
                    city: "Town".to_string(),
                    state: "IL".to_string(),
                    zip: "60000".to_string(),
                    phone,
                    email,
                    is_club_member: member,
                    fees_paid_cents: 0,
                },
                vehicles,
                vendor_booths,
                tshirt_orders,
                fees_due_cents: 0,
                refund_due_cents: 0,
            });
        }

        let owner_rows = OwnerRowData::from_registrations(&regs);
        let expected_owners = regs.iter().filter(|r| !r.vehicles.is_empty()).count();
        if owner_rows.len() != expected_owners {
            app.prop_failures
                .push("owners filter count mismatch".to_string());
        }
        for row in &owner_rows {
            if !row.car_numbers.windows(2).all(|w| w[0] <= w[1]) {
                app.prop_failures
                    .push("owner car_numbers not sorted ascending".to_string());
            }
            if !row.phone_text.is_empty() && row.phone_text.len() != 12 {
                app.prop_failures
                    .push(format!("owner phone not dashed: '{}'", row.phone_text));
            }
        }
        let mut o_state = OwnersTableState::default();
        o_state.set_rows(owner_rows);
        for col in OwnersSortColumn::ALL {
            o_state.click_header(col);
            if o_state.sort_column() != col {
                app.prop_failures
                    .push("owners sort column mismatch".to_string());
            }
            if matches!(
                col,
                OwnersSortColumn::Name | OwnersSortColumn::Phone | OwnersSortColumn::Email
            ) {
                for pair in o_state.rows().windows(2) {
                    let a = &pair[0];
                    let b = &pair[1];
                    let primary = match col {
                        OwnersSortColumn::Name => a
                            .last_name
                            .to_lowercase()
                            .cmp(&b.last_name.to_lowercase())
                            .then_with(|| {
                                a.first_name
                                    .to_lowercase()
                                    .cmp(&b.first_name.to_lowercase())
                            }),
                        OwnersSortColumn::Phone => a
                            .phone_text
                            .to_lowercase()
                            .cmp(&b.phone_text.to_lowercase()),
                        OwnersSortColumn::Email => a
                            .email_text
                            .to_lowercase()
                            .cmp(&b.email_text.to_lowercase()),
                        _ => unreachable!(),
                    };
                    let directed = if o_state.sort_direction() == SortDirection::Ascending {
                        primary
                    } else {
                        primary.reverse()
                    };
                    let full = directed
                        .then_with(|| a.last_name.to_lowercase().cmp(&b.last_name.to_lowercase()))
                        .then_with(|| {
                            a.first_name
                                .to_lowercase()
                                .cmp(&b.first_name.to_lowercase())
                        })
                        .then_with(|| a.person_id.cmp(&b.person_id));
                    if full == Ordering::Greater {
                        app.prop_failures
                            .push(format!("owners text sort out of order on {col:?}"));
                    }
                }
            }
            o_state.click_header(col);
            if o_state.sort_column() != col {
                app.prop_failures
                    .push("owners sort column mismatch".to_string());
            }
        }

        let veh_rows = VehicleRowData::from_registrations(&regs);
        let expected_veh: usize = regs.iter().map(|r| r.vehicles.len()).sum();
        if veh_rows.len() != expected_veh {
            app.prop_failures
                .push("vehicles count mismatch".to_string());
        }
        let mut v_state = VehiclesTableState::default();
        v_state.set_rows(veh_rows);
        for col in VehiclesSortColumn::ALL {
            v_state.click_header(col);
            if v_state.sort_column() != col {
                app.prop_failures
                    .push("vehicles sort column mismatch".to_string());
            }
            if matches!(
                col,
                VehiclesSortColumn::Make
                    | VehiclesSortColumn::Model
                    | VehiclesSortColumn::Name
                    | VehiclesSortColumn::Phone
            ) {
                for pair in v_state.rows().windows(2) {
                    let a = &pair[0];
                    let b = &pair[1];
                    let primary = match col {
                        VehiclesSortColumn::Make => {
                            a.make.to_lowercase().cmp(&b.make.to_lowercase())
                        }
                        VehiclesSortColumn::Model => {
                            a.model.to_lowercase().cmp(&b.model.to_lowercase())
                        }
                        VehiclesSortColumn::Name => a
                            .last_name
                            .to_lowercase()
                            .cmp(&b.last_name.to_lowercase())
                            .then_with(|| {
                                a.first_name
                                    .to_lowercase()
                                    .cmp(&b.first_name.to_lowercase())
                            }),
                        VehiclesSortColumn::Phone => a
                            .phone_text
                            .to_lowercase()
                            .cmp(&b.phone_text.to_lowercase()),
                        _ => unreachable!(),
                    };
                    let directed = if v_state.sort_direction() == SortDirection::Ascending {
                        primary
                    } else {
                        primary.reverse()
                    };
                    let full = directed
                        .then_with(|| a.car_number.cmp(&b.car_number))
                        .then_with(|| a.vehicle_id.cmp(&b.vehicle_id));
                    if full == Ordering::Greater {
                        app.prop_failures
                            .push(format!("vehicles text sort out of order on {col:?}"));
                    }
                }
            }
            v_state.click_header(col);
            if v_state.sort_column() != col {
                app.prop_failures
                    .push("vehicles sort column mismatch".to_string());
            }
        }

        let ven_rows = VendorRowData::from_registrations(&regs);
        let expected_ven: usize = regs.iter().map(|r| r.vendor_booths.len()).sum();
        if ven_rows.len() != expected_ven {
            app.prop_failures.push("vendors count mismatch".to_string());
        }
        let mut b_state = VendorsTableState::default();
        b_state.set_rows(ven_rows);
        for col in VendorsSortColumn::ALL {
            b_state.click_header(col);
            if b_state.sort_column() != col {
                app.prop_failures
                    .push("vendors sort column mismatch".to_string());
            }
            if matches!(
                col,
                VendorsSortColumn::Name
                    | VendorsSortColumn::Company
                    | VendorsSortColumn::Phone
                    | VendorsSortColumn::Description
            ) {
                for pair in b_state.rows().windows(2) {
                    let a = &pair[0];
                    let b = &pair[1];
                    let primary = match col {
                        VendorsSortColumn::Name => a
                            .last_name
                            .to_lowercase()
                            .cmp(&b.last_name.to_lowercase())
                            .then_with(|| {
                                a.first_name
                                    .to_lowercase()
                                    .cmp(&b.first_name.to_lowercase())
                            }),
                        VendorsSortColumn::Company => a
                            .company_text
                            .to_lowercase()
                            .cmp(&b.company_text.to_lowercase()),
                        VendorsSortColumn::Phone => a
                            .phone_text
                            .to_lowercase()
                            .cmp(&b.phone_text.to_lowercase()),
                        VendorsSortColumn::Description => a
                            .description
                            .to_lowercase()
                            .cmp(&b.description.to_lowercase()),
                        _ => unreachable!(),
                    };
                    let directed = if b_state.sort_direction() == SortDirection::Ascending {
                        primary
                    } else {
                        primary.reverse()
                    };
                    let full = directed
                        .then_with(|| a.last_name.to_lowercase().cmp(&b.last_name.to_lowercase()))
                        .then_with(|| {
                            a.first_name
                                .to_lowercase()
                                .cmp(&b.first_name.to_lowercase())
                        })
                        .then_with(|| a.booth_id.cmp(&b.booth_id));
                    if full == Ordering::Greater {
                        app.prop_failures
                            .push(format!("vendors text sort out of order on {col:?}"));
                    }
                }
            }
            b_state.click_header(col);
            if b_state.sort_column() != col {
                app.prop_failures
                    .push("vendors sort column mismatch".to_string());
            }
        }

        let ts_rows = TShirtRowData::from_registrations(&regs);
        let expected_ts = regs.iter().filter(|r| !r.tshirt_orders.is_empty()).count();
        if ts_rows.len() != expected_ts {
            app.prop_failures
                .push("tshirts filter count mismatch".to_string());
        }
        for row in &ts_rows {
            for i in 0..6 {
                let expected = if row.quantities[i] == 0 {
                    "-".to_string()
                } else {
                    row.quantities[i].to_string()
                };
                if row.quantity_texts[i] != expected {
                    app.prop_failures
                        .push("tshirt zero dash format mismatch".to_string());
                }
            }
            if !row.phone_text.is_empty()
                && row.phone_text != format_phone_dashes(&row.phone_text.replace('-', ""))
            {
                app.prop_failures
                    .push("tshirt phone format mismatch".to_string());
            }
        }
        let mut t_state = TShirtsTableState::default();
        t_state.set_rows(ts_rows);
        for col in TShirtsSortColumn::ALL {
            if col == TShirtsSortColumn::Name {
                t_state.click_header(TShirtsSortColumn::Phone);
            }
            t_state.click_header(col);
            if t_state.sort_direction() != SortDirection::Ascending {
                app.prop_failures
                    .push("tshirts new column not ascending".to_string());
            }
            if matches!(col, TShirtsSortColumn::Name | TShirtsSortColumn::Phone) {
                for pair in t_state.rows().windows(2) {
                    let a = &pair[0];
                    let b = &pair[1];
                    let primary = match col {
                        TShirtsSortColumn::Name => a
                            .last_name
                            .to_lowercase()
                            .cmp(&b.last_name.to_lowercase())
                            .then_with(|| {
                                a.first_name
                                    .to_lowercase()
                                    .cmp(&b.first_name.to_lowercase())
                            }),
                        TShirtsSortColumn::Phone => a
                            .phone_text
                            .to_lowercase()
                            .cmp(&b.phone_text.to_lowercase()),
                        _ => unreachable!(),
                    };
                    let full = primary
                        .then_with(|| a.last_name.to_lowercase().cmp(&b.last_name.to_lowercase()))
                        .then_with(|| {
                            a.first_name
                                .to_lowercase()
                                .cmp(&b.first_name.to_lowercase())
                        })
                        .then_with(|| a.person_id.cmp(&b.person_id));
                    if full == Ordering::Greater {
                        app.prop_failures
                            .push(format!("tshirts text sort out of order on {col:?}"));
                    }
                }
            }
            t_state.click_header(col);
        }

        app.check_count += 1;
    }
}
