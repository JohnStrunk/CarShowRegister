use car_show_register::csv_import::{
    ConflictResolution, CsvImportSession, commit_csv_import, parse_vehicles_csv,
};
use car_show_register::registration::{
    InitialItems, PersonInput, TShirtOrderInput, TShirtSize, VehicleInput, VendorBoothInput,
    create_person_with_paid, list_people,
};
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("a resolved CSV import with new and updated records is committed")]
fn imp_commit_mix(app: &mut AppWorld) {
    let db_path = app.ensure_temp_dir().join("commit-mix.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("create db");
    create_person_with_paid(
        &mut db,
        &PersonInput {
            first_name: "Bob".to_string(),
            last_name: "Smith".to_string(),
            street_address: "100 Main St".to_string(),
            city: "Cocoa".to_string(),
            state: "FL".to_string(),
            zip: "32922".to_string(),
            phone: Some("3215550100".to_string()),
            email: None,
            is_club_member: true,
        },
        &InitialItems {
            vehicles: vec![VehicleInput {
                year: 1957,
                make: "Buick".to_string(),
                model: "Roadmaster".to_string(),
                is_featured: true,
            }],
            vendor_booths: vec![VendorBoothInput {
                quantity: 1,
                company_name: Some("Bob Co".to_string()),
                description: "Parts".to_string(),
            }],
            tshirt_orders: vec![TShirtOrderInput {
                size: TShirtSize::L,
                quantity: 2,
            }],
        },
        4500,
    )
    .unwrap();

    let csv = concat!(
        "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
        "Smith,Bob,3215550100,100 Main St,Cocoa,FL,32922,bob@example.com,Buick,1957,Special,X\r\n",
        "Grace,Ada,3215550199,50 Code St,Cocoa,FL,32922,,Ford,1965,Mustang,\r\n",
    );
    let regs = list_people(&db).unwrap();
    let mut session = CsvImportSession::new(parse_vehicles_csv(csv).unwrap(), regs);
    // Vehicle near-match conflict on Bob's 1957 Buick Roadmaster vs Special
    session.resolve_current(ConflictResolution::UseImported);
    assert!(session.is_complete());
    let summary = commit_csv_import(&mut db, &session.into_plan().unwrap()).unwrap();
    let _ = db.close();
    app.imp_summary = Some(summary);
    app.imp_db_path = Some(db_path);
}
