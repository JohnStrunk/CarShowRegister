use std::cell::{Cell, RefCell};

use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use rstest_bdd_macros::when;

use car_show_register::registration::{
    InitialItems, PersonInput, ShowPrices, TShirtOrderInput, TShirtSize, VehicleInput,
    VendorBoothInput, compute_refund_due_cents, create_person, set_fees_paid, update_show_prices,
};

use crate::steps::app_world::AppWorld;

#[when("fees are evaluated for random prices, memberships, and item mixes")]
fn eval_rand_fees(app: &mut AppWorld) {
    let db = app.active_db.take().expect("active_db must be open");
    let db_cell = RefCell::new(db);
    let mut runner = TestRunner::new(ProptestConfig::with_cases(24));
    let mut failures = Vec::new();
    let count = Cell::new(0usize);

    let strat = (
        0..=5000i64,
        0..=5000i64,
        0..=10000i64,
        0..=4000i64,
        any::<bool>(),
        0..=4usize,
        1..=5i64,
        1..=5i64,
        0..=50000i64,
    );

    let res = runner.run(
        &strat,
        |(mem_fee, non_fee, booth_fee, shirt_fee, is_member, v_cnt, b_qty, s_qty, paid)| {
            count.set(count.get() + 1);
            let mut db_ref = db_cell.borrow_mut();
            let mut prices = ShowPrices {
                member_vehicle_fee_cents: mem_fee,
                non_member_vehicle_fee_cents: non_fee,
                booth_space_fee_cents: booth_fee,
                ..ShowPrices::default()
            };
            prices.tshirt_prices.insert(TShirtSize::XL, shirt_fee);
            update_show_prices(&mut db_ref, &prices).expect("update_show_prices");

            let vehicles: Vec<VehicleInput> = (0..v_cnt)
                .map(|_| VehicleInput {
                    year: 1970,
                    make: "Ford".into(),
                    model: "Bronco".into(),
                    is_featured: false,
                })
                .collect();
            let reg = create_person(
                &mut db_ref,
                &PersonInput {
                    first_name: "Prop".into(),
                    last_name: "Fee".into(),
                    street_address: "1 Way".into(),
                    city: "Mesa".into(),
                    state: "AZ".into(),
                    zip: "85201".into(),
                    phone: Some("4805550100".into()),
                    email: Some("pf@example.com".into()),
                    is_club_member: is_member,
                },
                &InitialItems {
                    vehicles,
                    vendor_booths: vec![VendorBoothInput {
                        quantity: b_qty,
                        company_name: None,
                        description: "Merch".into(),
                    }],
                    tshirt_orders: vec![TShirtOrderInput {
                        size: TShirtSize::XL,
                        quantity: s_qty,
                    }],
                },
            )
            .expect("create_person");
            let reg = set_fees_paid(&mut db_ref, reg.person.id, paid).expect("set_fees_paid");

            let v_fee = if is_member { mem_fee } else { non_fee };
            let expected_due = (v_cnt as i64) * v_fee + b_qty * booth_fee + s_qty * shirt_fee;
            let expected_refund = compute_refund_due_cents(paid, expected_due);
            prop_assert_eq!(reg.fees_due_cents, expected_due);
            prop_assert_eq!(reg.refund_due_cents, expected_refund);
            Ok(())
        },
    );

    if let Err(err) = res {
        failures.push(format!("{err:?}"));
    }
    app.active_db = Some(db_cell.into_inner());
    app.check_count = count.get();
    app.prop_failures = failures;
}
