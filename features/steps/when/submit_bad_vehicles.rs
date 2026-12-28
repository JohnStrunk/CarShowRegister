use rstest_bdd_macros::when;

use car_show_register::registration::{InitialItems, PersonInput, VehicleInput, create_person};

use crate::steps::app_world::AppWorld;

fn owner() -> PersonInput {
    PersonInput {
        first_name: "Veh".to_string(),
        last_name: "Check".to_string(),
        street_address: "1 Rd".to_string(),
        city: "Omaha".to_string(),
        state: "NE".to_string(),
        zip: "68101".to_string(),
        phone: Some("4025550100".to_string()),
        email: Some("veh@example.com".to_string()),
        is_club_member: false,
    }
}

#[when("the organizer submits vehicles with invalid year or blank make or model")]
fn submit_bad_vehicles(app: &mut AppWorld) {
    let db = app.active_db.as_mut().expect("active_db must be open");
    let cases = [
        (
            "year 999",
            VehicleInput {
                year: 999,
                make: "Ford".into(),
                model: "A".into(),
                is_featured: false,
            },
        ),
        (
            "year 10000",
            VehicleInput {
                year: 10000,
                make: "Ford".into(),
                model: "A".into(),
                is_featured: false,
            },
        ),
        (
            "blank make",
            VehicleInput {
                year: 1966,
                make: "  ".into(),
                model: "GTO".into(),
                is_featured: false,
            },
        ),
        (
            "blank model",
            VehicleInput {
                year: 1966,
                make: "Pontiac".into(),
                model: "".into(),
                is_featured: false,
            },
        ),
    ];

    app.prop_failures.clear();
    app.check_count = 0;
    for (label, v) in cases {
        app.check_count += 1;
        let res = create_person(
            db,
            &owner(),
            &InitialItems {
                vehicles: vec![v],
                ..InitialItems::default()
            },
        );
        if res.is_ok() {
            app.prop_failures
                .push(format!("{label} unexpectedly succeeded"));
        }
    }
}
