use car_show_register::registration::{
    InitialItems, PersonInput, ShowConfig, ShowInfo, ShowPrices, VehicleInput, create_person,
    update_show_config,
};
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given(
    "a show database has {count:usize} registered vehicles and show metadata \"{name}\" from \"{start}\" to \"{end}\""
)]
fn rpt_many_vehicles(app: &mut AppWorld, count: usize, name: String, start: String, end: String) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("reports-many-vehicles.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("create many vehicles db");
    let cfg = ShowConfig {
        info: ShowInfo {
            show_name: Some(name),
            start_date: Some(start),
            end_date: Some(end),
        },
        prices: ShowPrices::default(),
    };
    update_show_config(&mut db, &cfg).expect("save show metadata");

    for idx in 0..count {
        create_person(
            &mut db,
            &PersonInput {
                first_name: format!("Driver{idx}"),
                last_name: format!("Owner{idx:03}"),
                street_address: "100 Main St".to_string(),
                city: "Springfield".to_string(),
                state: "IL".to_string(),
                zip: "62701".to_string(),
                phone: Some("5551234567".to_string()),
                email: None,
                is_club_member: idx % 2 == 0,
            },
            &InitialItems {
                vehicles: vec![VehicleInput {
                    year: 1960 + ((idx % 40) as i64),
                    make: "Ford".to_string(),
                    model: "Mustang".to_string(),
                    is_featured: false,
                }],
                ..InitialItems::default()
            },
        )
        .expect("insert vehicle owner");
    }

    db.close().expect("close many vehicles db");
    app.existing_file = Some(db_path);
}
