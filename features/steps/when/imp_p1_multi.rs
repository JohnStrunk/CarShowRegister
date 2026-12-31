use car_show_register::csv_import::{CsvImportSession, parse_vehicles_csv};
use car_show_register::registration::{
    InitialItems, PersonInput, VehicleInput, create_person, list_people,
};
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("Pass 1 reconciles a row matching two existing people")]
fn imp_p1_multi(app: &mut AppWorld) {
    let db_path = app.ensure_temp_dir().join("p1-multi.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("create db");
    create_person(
        &mut db,
        &PersonInput {
            first_name: "John".to_string(),
            last_name: "Doe".to_string(),
            street_address: "10 Elm St".to_string(),
            city: "Cocoa".to_string(),
            state: "FL".to_string(),
            zip: "32922".to_string(),
            phone: Some("3215550111".to_string()),
            email: None,
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1969,
                make: "Ford".to_string(),
                model: "Mustang".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![],
            tshirt_orders: vec![],
        },
    )
    .unwrap();
    create_person(
        &mut db,
        &PersonInput {
            first_name: "John".to_string(),
            last_name: "Doe".to_string(),
            street_address: "99 Oak St".to_string(),
            city: "Cocoa".to_string(),
            state: "FL".to_string(),
            zip: "32922".to_string(),
            phone: None,
            email: Some("john@example.com".to_string()),
            is_club_member: false,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1970,
                make: "Chevy".to_string(),
                model: "Nova".to_string(),
                is_featured: false,
            }],
            vendor_booths: vec![],
            tshirt_orders: vec![],
        },
    )
    .unwrap();
    let regs = list_people(&db).unwrap();
    let _ = db.close();

    let csv = concat!(
        "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
        "Doe,John,3215550111,10 Elm St,Cocoa,FL,32922,john@example.com,Dodge,1971,Charger,\r\n",
    );
    app.imp_session = Some(CsvImportSession::new(
        parse_vehicles_csv(csv).unwrap(),
        regs,
    ));
}
