use std::cell::RefCell;

use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use rstest_bdd_macros::when;

use car_show_register::registration::{
    InitialItems, PersonInput, TShirtOrderInput, TShirtSize, VehicleInput, add_vehicle,
    create_person, remove_vehicle,
};

use crate::steps::app_world::AppWorld;

#[when("random vehicle additions and removals are executed")]
fn rand_vehicle_ops(app: &mut AppWorld) {
    let db = app.active_db.take().expect("active_db must be open");
    let db_cell = RefCell::new(db);
    let owner_id = {
        let mut db_ref = db_cell.borrow_mut();
        create_person(
            &mut db_ref,
            &PersonInput {
                first_name: "Prop".to_string(),
                last_name: "Owner".to_string(),
                street_address: "1 Ave".to_string(),
                city: "Reno".to_string(),
                state: "NV".to_string(),
                zip: "89501".to_string(),
                phone: Some("7755550100".to_string()),
                email: Some("prop@example.com".to_string()),
                is_club_member: false,
            },
            &InitialItems {
                tshirt_orders: vec![TShirtOrderInput {
                    size: TShirtSize::M,
                    quantity: 1,
                }],
                ..InitialItems::default()
            },
        )
        .expect("create anchor owner")
        .person
        .id
    };

    let mut runner = TestRunner::new(ProptestConfig::with_cases(16));
    let active_ids = RefCell::new(Vec::<i64>::new());
    let assigned = RefCell::new(Vec::<i64>::new());
    let mut failures = Vec::new();

    let result = runner.run(&prop::collection::vec(any::<bool>(), 1..=12), |ops| {
        let mut db_ref = db_cell.borrow_mut();
        let mut active = active_ids.borrow_mut();
        let mut nums = assigned.borrow_mut();
        for add_op in ops {
            if add_op || active.is_empty() {
                let v = add_vehicle(
                    &mut db_ref,
                    owner_id,
                    &VehicleInput {
                        year: 1975,
                        make: "Pontiac".to_string(),
                        model: "Firebird".to_string(),
                        is_featured: false,
                    },
                )
                .expect("add_vehicle");
                active.push(v.id);
                nums.push(v.car_number);
            } else {
                let id = active.pop().expect("non-empty");
                remove_vehicle(&mut db_ref, id).expect("remove_vehicle");
            }
        }
        Ok(())
    });

    if let Err(err) = result {
        failures.push(format!("{err:?}"));
    }
    app.active_db = Some(db_cell.into_inner());
    app.car_numbers = assigned.into_inner();
    app.prop_failures = failures;
}
