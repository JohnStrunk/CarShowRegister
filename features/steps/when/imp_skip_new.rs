use car_show_register::csv_import::{
    CsvImportPlan, ImportPersonData, PlannedNewPerson, commit_csv_import,
};
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("a brand-new person has all vehicles skipped during Pass 2")]
fn imp_skip_new(app: &mut AppWorld) {
    let db_path = app.ensure_temp_dir().join("skip-new.sqlite");
    let mut db = ShowDatabase::create_new(&db_path).expect("create db");
    let plan = CsvImportPlan {
        new_people: vec![PlannedNewPerson {
            person: ImportPersonData {
                first_name: "Ghost".to_string(),
                last_name: "Owner".to_string(),
                street_address: "1 Nowhere".to_string(),
                city: "Cocoa".to_string(),
                state: "FL".to_string(),
                zip: "32922".to_string(),
                phone: Some("3215550999".to_string()),
                email: None,
                is_club_member: false,
            },
            vehicles: vec![],
        }],
        ..CsvImportPlan::default()
    };
    let summary = commit_csv_import(&mut db, &plan).expect("commit");
    let _ = db.close();
    app.imp_summary = Some(summary);
    app.imp_db_path = Some(db_path);
}
