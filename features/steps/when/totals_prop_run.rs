use std::collections::BTreeSet;

use car_show_register::people_table::{PeopleTableState, PersonRowData, format_due_usd};
use car_show_register::registration::{
    Person, PersonRegistration, ShowConfig, TShirtOrder, TShirtSize, Vehicle, VendorBooth,
};
use car_show_register::reports::{
    LocalDateTime, ReportFilter, ReportKind, build_report_table_sorted_filtered,
};
use car_show_register::view_tables::{
    AmtDueFilter, OwnerRowData, OwnersFilter, OwnersTableState, TShirtRowData, TShirtsFilter,
    TShirtsTableState, VehicleRowData, VehiclesFilter, VehiclesTableState, VendorRowData,
    VendorsFilter, VendorsTableState, YesNoFilter,
};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

fn arb_regs() -> impl Strategy<Value = Vec<PersonRegistration>> {
    proptest::collection::vec(
        (
            any::<bool>(),
            proptest::option::of("[0-9]{10}"),
            proptest::option::of("[a-z]{3}@x\\.com"),
            proptest::collection::vec((1950i64..2026, any::<bool>()), 0..3),
            proptest::collection::vec(1i64..10, 0..3),
            proptest::collection::vec((0usize..6, 1i64..8), 0..4),
            0i64..50000,
            0i64..50000,
        ),
        0..10,
    )
    .prop_map(|items| {
        items
            .into_iter()
            .enumerate()
            .map(
                |(
                    idx,
                    (
                        is_member,
                        phone,
                        email,
                        cars,
                        booths,
                        shirts,
                        fees_due_cents,
                        fees_paid_cents,
                    ),
                )| {
                    let person_id = (idx + 1) as i64;
                    let vehicles = cars
                        .into_iter()
                        .enumerate()
                        .map(|(v_i, (year, is_featured))| Vehicle {
                            id: person_id * 100 + v_i as i64,
                            person_id,
                            car_number: person_id * 100 + v_i as i64,
                            year,
                            make: if v_i % 2 == 0 {
                                "Ford".to_string()
                            } else {
                                "Chevy".to_string()
                            },
                            model: "Model".to_string(),
                            is_featured,
                        })
                        .collect();
                    let vendor_booths = booths
                        .into_iter()
                        .enumerate()
                        .map(|(b_i, quantity)| VendorBooth {
                            id: person_id * 100 + b_i as i64,
                            person_id,
                            quantity,
                            company_name: None,
                            description: "Desc".to_string(),
                        })
                        .collect();
                    let mut by_size = [0i64; 6];
                    for (s_idx, qty) in shirts {
                        by_size[s_idx] = qty;
                    }
                    let tshirt_orders = by_size
                        .into_iter()
                        .enumerate()
                        .filter(|(_, q)| *q > 0)
                        .map(|(s_idx, quantity)| TShirtOrder {
                            person_id,
                            size: TShirtSize::ALL[s_idx],
                            quantity,
                        })
                        .collect();
                    PersonRegistration {
                        person: Person {
                            id: person_id,
                            first_name: format!("F{person_id}"),
                            last_name: format!("L{person_id}"),
                            street_address: "1 Main".to_string(),
                            city: "Town".to_string(),
                            state: "FL".to_string(),
                            zip: "32000".to_string(),
                            phone,
                            email,
                            is_club_member: is_member,
                            fees_paid_cents,
                        },
                        vehicles,
                        vendor_booths,
                        tshirt_orders,
                        fees_due_cents,
                        refund_due_cents: (fees_paid_cents - fees_due_cents).max(0),
                    }
                },
            )
            .collect()
    })
}

#[when("table totals are property-tested across random registrations and filters")]
fn totals_prop_run(app: &mut AppWorld) {
    app.prop_failures.clear();
    let cfg = ShowConfig::default();
    let now = LocalDateTime {
        year: 2026,
        month: 12,
        day: 28,
        hour: 12,
        minute: 0,
    };
    let mut runner = TestRunner::new(Config::with_cases(32));
    let yes_no = prop_oneof![
        Just(YesNoFilter::All),
        Just(YesNoFilter::Yes),
        Just(YesNoFilter::No)
    ];
    let amt_due = prop_oneof![
        Just(AmtDueFilter::All),
        Just(AmtDueFilter::OwesMoney),
        Just(AmtDueFilter::NeedsRefund)
    ];

    for _ in 0..32 {
        let regs = arb_regs().new_tree(&mut runner).expect("regs").current();
        let member_f = yes_no.new_tree(&mut runner).expect("mem").current();
        let phone_f = yes_no.new_tree(&mut runner).expect("phone").current();
        let feat_f = yes_no.new_tree(&mut runner).expect("feat").current();
        let due_f = amt_due.new_tree(&mut runner).expect("due").current();

        // People totals invariant
        let mut people = PeopleTableState::default();
        people.set_rows(regs.iter().map(PersonRowData::from_registration).collect());
        match people.totals() {
            None if !regs.is_empty() => app
                .prop_failures
                .push("people totals None on non-empty regs".to_string()),
            Some(pt) => {
                let exp_due: i128 = regs
                    .iter()
                    .map(|r| i128::from(r.fees_due_cents) - i128::from(r.person.fees_paid_cents))
                    .sum();
                if pt.person_count != regs.len() || pt.due_text != format_due_usd(exp_due) {
                    app.prop_failures
                        .push(format!("people totals mismatch: {pt:?}"));
                }
            }
            None => {}
        }

        // Owners totals match report
        let of = OwnersFilter {
            member: member_f,
            phone: phone_f,
            email: YesNoFilter::All,
            amt_due: due_f,
        };
        let mut owners = OwnersTableState::default();
        owners.set_filter(of.clone());
        owners.set_rows(OwnerRowData::from_registrations(&regs));
        let owner_report = build_report_table_sorted_filtered(
            &cfg,
            &regs,
            now,
            ReportKind::RegisteredOwners.default_sort(),
            &ReportFilter::Owners(of),
        );
        if owners.totals().map(|t| t.to_report_cells()) != owner_report.map(|r| r.totals_row) {
            app.prop_failures
                .push("owners totals diverged from report".to_string());
        }

        // Vehicles totals match report
        let vf = VehiclesFilter {
            featured: feat_f,
            member: member_f,
            phone: phone_f,
            ..VehiclesFilter::default()
        };
        let mut vehicles = VehiclesTableState::default();
        vehicles.set_filter(vf.clone());
        vehicles.set_rows(VehicleRowData::from_registrations(&regs));
        let veh_report = build_report_table_sorted_filtered(
            &cfg,
            &regs,
            now,
            ReportKind::RegisteredVehicles.default_sort(),
            &ReportFilter::Vehicles(vf),
        );
        if vehicles.totals().map(|t| t.to_report_cells()) != veh_report.map(|r| r.totals_row) {
            app.prop_failures
                .push("vehicles totals diverged from report".to_string());
        }

        // Vendors totals match report + deduplicate per person_id
        let vnf = VendorsFilter {
            phone: phone_f,
            amt_due: due_f,
        };
        let mut vendors = VendorsTableState::default();
        vendors.set_filter(vnf.clone());
        vendors.set_rows(VendorRowData::from_registrations(&regs));
        let vendor_report = build_report_table_sorted_filtered(
            &cfg,
            &regs,
            now,
            ReportKind::RegisteredVendors.default_sort(),
            &ReportFilter::Vendors(vnf),
        );
        if vendors.totals().map(|t| t.to_report_cells()) != vendor_report.map(|r| r.totals_row) {
            app.prop_failures
                .push("vendors totals diverged from report".to_string());
        }
        if let Some(vt) = vendors.totals() {
            let mut seen = BTreeSet::new();
            let expected_due: i128 = vendors
                .rows()
                .iter()
                .filter(|r| seen.insert(r.person_id))
                .map(|r| r.due_cents)
                .sum();
            if vt.total_due_cents != expected_due {
                app.prop_failures
                    .push("vendors totals did not deduplicate person_id".to_string());
            }
        }

        // Shirts totals match report
        let sf = TShirtsFilter {
            phone: phone_f,
            amt_due: due_f,
        };
        let mut shirts = TShirtsTableState::default();
        shirts.set_filter(sf.clone());
        shirts.set_rows(TShirtRowData::from_registrations(&regs));
        let shirt_report = build_report_table_sorted_filtered(
            &cfg,
            &regs,
            now,
            ReportKind::TShirtsOrdered.default_sort(),
            &ReportFilter::Shirts(sf),
        );
        if shirts.totals().map(|t| t.to_report_cells()) != shirt_report.map(|r| r.totals_row) {
            app.prop_failures
                .push("shirts totals diverged from report".to_string());
        }
    }
}
