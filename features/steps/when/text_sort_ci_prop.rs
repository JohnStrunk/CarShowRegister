use std::cmp::Ordering;

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use car_show_register::people_table::{
    PeopleSortColumn, PeopleTableState, PersonRowData, SortDirection,
};
use car_show_register::registration::{
    Person, PersonRegistration, TShirtOrder, TShirtSize, Vehicle, VendorBooth,
};
use car_show_register::view_tables::{
    OwnerRowData, OwnersSortColumn, OwnersTableState, TShirtRowData, TShirtsSortColumn,
    TShirtsTableState, VehicleRowData, VehiclesSortColumn, VehiclesTableState, VendorRowData,
    VendorsSortColumn, VendorsTableState,
};

use crate::steps::app_world::AppWorld;

fn ci_cmp(a: &str, b: &str) -> Ordering {
    a.to_lowercase().cmp(&b.to_lowercase())
}

fn ci_name_cmp(a_last: &str, a_first: &str, b_last: &str, b_first: &str) -> Ordering {
    ci_cmp(a_last, b_last).then_with(|| ci_cmp(a_first, b_first))
}

fn check_sorted<T>(
    failures: &mut Vec<String>,
    label: &str,
    rows: &[T],
    mut cmp_fn: impl FnMut(&T, &T) -> Ordering,
) {
    for pair in rows.windows(2) {
        if cmp_fn(&pair[0], &pair[1]) == Ordering::Greater {
            failures.push(format!("{label}: adjacent rows out of order"));
            break;
        }
    }
}

#[when("random mixed-case and Unicode text values are sorted across all registration tables")]
fn text_sort_ci_prop(app: &mut AppWorld) {
    app.check_count = 0;
    app.prop_failures.clear();

    let mut runner = TestRunner::new(Config::with_cases(24));
    let text_strat = "[A-Za-zÉéÄä]{1,6}";
    let opt_text_strat = proptest::option::of(text_strat);
    let person_strat = (
        text_strat,
        text_strat,
        opt_text_strat.clone(),
        text_strat,
        text_strat,
        opt_text_strat,
        text_strat,
    );
    let show_strat = proptest::collection::vec(person_strat, 0..16);

    for _ in 0..24 {
        let raw = show_strat
            .new_tree(&mut runner)
            .expect("generate show")
            .current();
        let regs: Vec<PersonRegistration> = raw
            .into_iter()
            .enumerate()
            .map(|(i, (first, last, email, make, model, company, desc))| {
                let id = i as i64 + 1;
                PersonRegistration {
                    person: Person {
                        id,
                        first_name: first,
                        last_name: last,
                        street_address: "1 Main St".to_string(),
                        city: "Town".to_string(),
                        state: "IL".to_string(),
                        zip: "60000".to_string(),
                        phone: Some("5551112222".to_string()),
                        email,
                        is_club_member: i % 2 == 0,
                        fees_paid_cents: 0,
                    },
                    vehicles: vec![Vehicle {
                        id: id * 10,
                        person_id: id,
                        car_number: id,
                        year: 1970,
                        make,
                        model,
                        is_featured: false,
                    }],
                    vendor_booths: vec![VendorBooth {
                        id: id * 100,
                        person_id: id,
                        quantity: 1,
                        company_name: company,
                        description: desc,
                    }],
                    tshirt_orders: vec![TShirtOrder {
                        person_id: id,
                        size: TShirtSize::M,
                        quantity: 1,
                    }],
                    fees_due_cents: 0,
                    refund_due_cents: 0,
                }
            })
            .collect();

        let mut people = PeopleTableState::default();
        people.set_rows(regs.iter().map(PersonRowData::from_registration).collect());
        for dir in [SortDirection::Ascending, SortDirection::Descending] {
            if dir == SortDirection::Descending {
                people.click_header(PeopleSortColumn::Name);
            }
            check_sorted(
                &mut app.prop_failures,
                &format!("People Name {dir:?}"),
                people.rows(),
                |a, b| {
                    let p = ci_name_cmp(&a.last_name, &a.first_name, &b.last_name, &b.first_name);
                    let d = if dir == SortDirection::Ascending {
                        p
                    } else {
                        p.reverse()
                    };
                    d.then_with(|| {
                        ci_name_cmp(&a.last_name, &a.first_name, &b.last_name, &b.first_name)
                    })
                    .then_with(|| a.id.cmp(&b.id))
                },
            );
            app.check_count += 1;
        }

        let mut owners = OwnersTableState::default();
        owners.set_rows(OwnerRowData::from_registrations(&regs));
        for col in [OwnersSortColumn::Name, OwnersSortColumn::Email] {
            if col != OwnersSortColumn::Name {
                owners.click_header(col);
            }
            for dir in [SortDirection::Ascending, SortDirection::Descending] {
                if dir == SortDirection::Descending {
                    owners.click_header(col);
                }
                check_sorted(
                    &mut app.prop_failures,
                    &format!("Owners {col:?} {dir:?}"),
                    owners.rows(),
                    |a, b| {
                        let p = match col {
                            OwnersSortColumn::Name => ci_name_cmp(
                                &a.last_name,
                                &a.first_name,
                                &b.last_name,
                                &b.first_name,
                            ),
                            OwnersSortColumn::Email => ci_cmp(&a.email_text, &b.email_text),
                            _ => unreachable!(),
                        };
                        let d = if dir == SortDirection::Ascending {
                            p
                        } else {
                            p.reverse()
                        };
                        d.then_with(|| {
                            ci_name_cmp(&a.last_name, &a.first_name, &b.last_name, &b.first_name)
                        })
                        .then_with(|| a.person_id.cmp(&b.person_id))
                    },
                );
                app.check_count += 1;
            }
        }

        let mut vehicles = VehiclesTableState::default();
        vehicles.set_rows(VehicleRowData::from_registrations(&regs));
        for col in [
            VehiclesSortColumn::Make,
            VehiclesSortColumn::Model,
            VehiclesSortColumn::Name,
        ] {
            vehicles.click_header(col);
            for dir in [SortDirection::Ascending, SortDirection::Descending] {
                if dir == SortDirection::Descending {
                    vehicles.click_header(col);
                }
                check_sorted(
                    &mut app.prop_failures,
                    &format!("Vehicles {col:?} {dir:?}"),
                    vehicles.rows(),
                    |a, b| {
                        let p = match col {
                            VehiclesSortColumn::Make => ci_cmp(&a.make, &b.make),
                            VehiclesSortColumn::Model => ci_cmp(&a.model, &b.model),
                            VehiclesSortColumn::Name => ci_name_cmp(
                                &a.last_name,
                                &a.first_name,
                                &b.last_name,
                                &b.first_name,
                            ),
                            _ => unreachable!(),
                        };
                        let d = if dir == SortDirection::Ascending {
                            p
                        } else {
                            p.reverse()
                        };
                        d.then_with(|| a.car_number.cmp(&b.car_number))
                            .then_with(|| a.vehicle_id.cmp(&b.vehicle_id))
                    },
                );
                app.check_count += 1;
            }
        }

        let mut vendors = VendorsTableState::default();
        vendors.set_rows(VendorRowData::from_registrations(&regs));
        for col in [
            VendorsSortColumn::Name,
            VendorsSortColumn::Company,
            VendorsSortColumn::Description,
        ] {
            if col != VendorsSortColumn::Name {
                vendors.click_header(col);
            }
            for dir in [SortDirection::Ascending, SortDirection::Descending] {
                if dir == SortDirection::Descending {
                    vendors.click_header(col);
                }
                check_sorted(
                    &mut app.prop_failures,
                    &format!("Vendors {col:?} {dir:?}"),
                    vendors.rows(),
                    |a, b| {
                        let p = match col {
                            VendorsSortColumn::Name => ci_name_cmp(
                                &a.last_name,
                                &a.first_name,
                                &b.last_name,
                                &b.first_name,
                            ),
                            VendorsSortColumn::Company => ci_cmp(&a.company_text, &b.company_text),
                            VendorsSortColumn::Description => {
                                ci_cmp(&a.description, &b.description)
                            }
                            _ => unreachable!(),
                        };
                        let d = if dir == SortDirection::Ascending {
                            p
                        } else {
                            p.reverse()
                        };
                        d.then_with(|| {
                            ci_name_cmp(&a.last_name, &a.first_name, &b.last_name, &b.first_name)
                        })
                        .then_with(|| a.booth_id.cmp(&b.booth_id))
                    },
                );
                app.check_count += 1;
            }
        }

        let mut shirts = TShirtsTableState::default();
        shirts.set_rows(TShirtRowData::from_registrations(&regs));
        for dir in [SortDirection::Ascending, SortDirection::Descending] {
            if dir == SortDirection::Descending {
                shirts.click_header(TShirtsSortColumn::Name);
            }
            check_sorted(
                &mut app.prop_failures,
                &format!("Shirts Name {dir:?}"),
                shirts.rows(),
                |a, b| {
                    let p = ci_name_cmp(&a.last_name, &a.first_name, &b.last_name, &b.first_name);
                    let d = if dir == SortDirection::Ascending {
                        p
                    } else {
                        p.reverse()
                    };
                    d.then_with(|| {
                        ci_name_cmp(&a.last_name, &a.first_name, &b.last_name, &b.first_name)
                    })
                    .then_with(|| a.person_id.cmp(&b.person_id))
                },
            );
            app.check_count += 1;
        }
    }
}
