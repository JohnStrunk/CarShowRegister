use std::collections::BTreeSet;

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use car_show_register::registration::{Person, PersonRegistration, Vehicle};
use car_show_register::view_tables::{
    MultiSelectFilter, VehicleRowData, VehiclesFilter, VehiclesTableState, YearRangeFilter,
    YesNoFilter, sanitize_year_input,
};

use crate::steps::app_world::AppWorld;

fn yn_from_u8(v: u8) -> YesNoFilter {
    match v % 3 {
        0 => YesNoFilter::All,
        1 => YesNoFilter::Yes,
        _ => YesNoFilter::No,
    }
}

#[when("random view table filters are evaluated")]
fn flt_prop_run(app: &mut AppWorld) {
    app.check_count = 0;
    app.prop_failures.clear();

    let mut runner = TestRunner::new(Config::with_cases(32));
    let makes = ["Chevy", "Dodge", "Ford", "Pontiac"];
    let models = ["Bel Air", "Camaro", "Charger", "GTO", "Mustang"];
    let car_strat = proptest::collection::vec(
        (
            1920i64..2026,
            0usize..makes.len(),
            0usize..models.len(),
            any::<bool>(),
            any::<bool>(),
            any::<bool>(),
        ),
        0..12,
    );
    let filter_strat = (
        0u8..3,
        0u8..3,
        0u8..3,
        proptest::option::of(1920i64..2026),
        proptest::option::of(1920i64..2026),
        proptest::collection::vec(0usize..makes.len(), 0..3),
        proptest::collection::vec(0usize..models.len(), 0..3),
    );
    let text_strat = "[0-9A-Za-z -]{0,8}";

    for _ in 0..32 {
        let raw_cars = car_strat.new_tree(&mut runner).expect("cars").current();
        let (f_feat, f_mem, f_phone, y_min, y_max, f_makes, f_models) = filter_strat
            .new_tree(&mut runner)
            .expect("filter")
            .current();
        let raw_year = text_strat
            .new_tree(&mut runner)
            .expect("year text")
            .current();

        let sanitized = sanitize_year_input(&raw_year);
        if !sanitized.chars().all(|c| c.is_ascii_digit()) {
            app.prop_failures
                .push(format!("non-digit in sanitized year: '{sanitized}'"));
        }

        let regs: Vec<PersonRegistration> = raw_cars
            .into_iter()
            .enumerate()
            .map(|(i, (year, mk, md, featured, member, has_phone))| {
                let id = i as i64 + 1;
                PersonRegistration {
                    person: Person {
                        id,
                        first_name: format!("F{id}"),
                        last_name: format!("L{id}"),
                        street_address: "1 St".to_string(),
                        city: "Town".to_string(),
                        state: "IL".to_string(),
                        zip: "60000".to_string(),
                        phone: has_phone.then(|| "5551234567".to_string()),
                        email: None,
                        is_club_member: member,
                        fees_paid_cents: 0,
                    },
                    vehicles: vec![Vehicle {
                        id,
                        person_id: id,
                        car_number: id,
                        year,
                        make: makes[mk].to_string(),
                        model: models[md].to_string(),
                        is_featured: featured,
                    }],
                    vendor_booths: vec![],
                    tshirt_orders: vec![],
                    fees_due_cents: 0,
                    refund_due_cents: 0,
                }
            })
            .collect();

        let mut make_filter = MultiSelectFilter::default();
        for idx in f_makes {
            make_filter.set_selected(makes[idx], true);
        }
        let mut model_filter = MultiSelectFilter::default();
        for idx in f_models {
            model_filter.set_selected(models[idx], true);
        }

        let filter = VehiclesFilter {
            year: YearRangeFilter {
                min: y_min,
                max: y_max,
            },
            make: make_filter,
            model: model_filter,
            featured: yn_from_u8(f_feat),
            member: yn_from_u8(f_mem),
            phone: yn_from_u8(f_phone),
        };

        let all_rows = VehicleRowData::from_registrations(&regs);
        let mut state = VehiclesTableState::default();
        state.set_rows(all_rows.clone());
        state.set_filter(filter.clone());

        let expected_ids: BTreeSet<i64> = all_rows
            .iter()
            .filter(|r| {
                let ok_feat = match filter.featured {
                    YesNoFilter::All => true,
                    YesNoFilter::Yes => r.is_featured,
                    YesNoFilter::No => !r.is_featured,
                };
                let ok_mem = match filter.member {
                    YesNoFilter::All => true,
                    YesNoFilter::Yes => r.is_club_member,
                    YesNoFilter::No => !r.is_club_member,
                };
                let ok_phone = match filter.phone {
                    YesNoFilter::All => true,
                    YesNoFilter::Yes => !r.phone_text.is_empty(),
                    YesNoFilter::No => r.phone_text.is_empty(),
                };
                let ok_min = filter.year.min.is_none_or(|m| r.year >= m);
                let ok_max = filter.year.max.is_none_or(|m| r.year <= m);
                let ok_make = !filter.make.is_active() || filter.make.is_selected(&r.make);
                let ok_model = !filter.model.is_active() || filter.model.is_selected(&r.model);
                ok_feat && ok_mem && ok_phone && ok_min && ok_max && ok_make && ok_model
            })
            .map(|r| r.car_number)
            .collect();

        let actual_ids: BTreeSet<i64> = state.rows().iter().map(|r| r.car_number).collect();
        if actual_ids != expected_ids {
            app.prop_failures.push(format!(
                "AND filter mismatch: expected {expected_ids:?}, got {actual_ids:?}"
            ));
        }

        // Prune check: calling set_rows removes any stale Make/Model not present in all_rows.
        state.set_rows(all_rows.clone());
        let valid_makes: BTreeSet<String> = all_rows.iter().map(|r| r.make.clone()).collect();
        for selected in state.filter().make.selected_sorted() {
            if !valid_makes.contains(&selected) {
                app.prop_failures
                    .push(format!("stale Make not pruned: '{selected}'"));
            }
        }
        let valid_models: BTreeSet<String> = all_rows.iter().map(|r| r.model.clone()).collect();
        for selected in state.filter().model.selected_sorted() {
            if !valid_models.contains(&selected) {
                app.prop_failures
                    .push(format!("stale Model not pruned: '{selected}'"));
            }
        }

        // Reset restores all rows and clears filter.
        state.reset();
        if state.has_active_filter() || !state.rows().is_empty() {
            app.prop_failures
                .push("reset did not clear filter and rows".to_string());
        }

        app.check_count += 1;
    }
}
