use car_show_register::csv_import::{CsvImportSession, parse_vehicles_csv};
use car_show_register::registration::list_people;
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_export_helper::seed_csv_export_db;

#[when("Pass 2 reconciles a vehicle matching year and make with a different model")]
fn imp_p2_near(app: &mut AppWorld) {
    let db_path = app.ensure_temp_dir().join("p2-near.sqlite");
    seed_csv_export_db(&db_path);
    let db = ShowDatabase::open_existing(&db_path).expect("open db");
    let regs = list_people(&db).expect("list");
    let _ = db.close();
    let csv = concat!(
        "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
        "Smith,Bob,3215550100,100 Main St,Cocoa,FL,32922,,Buick,1957,Special,X\r\n",
    );
    app.imp_session = Some(CsvImportSession::new(
        parse_vehicles_csv(csv).unwrap(),
        regs,
    ));
}
