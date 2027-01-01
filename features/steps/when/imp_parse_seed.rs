use car_show_register::csv_export::build_vehicles_csv;
use car_show_register::csv_import::parse_vehicles_csv;
use car_show_register::registration::list_people;
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_export_helper::seed_csv_export_db;

#[when("vehicle CSV import parses an exported seeded CSV")]
fn imp_parse_seed(app: &mut AppWorld) {
    let db_path = app.ensure_temp_dir().join("parse-seed.sqlite");
    seed_csv_export_db(&db_path);
    let db = ShowDatabase::open_existing(&db_path).expect("open seeded db");
    let regs = list_people(&db).expect("list people");
    let (csv, _) = build_vehicles_csv(&regs);
    let _ = db.close();
    app.imp_parsed_rows = parse_vehicles_csv(&csv).expect("parse exported csv");
}
