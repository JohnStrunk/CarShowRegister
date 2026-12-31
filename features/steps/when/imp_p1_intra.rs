use car_show_register::csv_import::{CsvImportSession, parse_vehicles_csv};
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("Pass 1 reconciles two CSV rows for the same person with differing phone numbers")]
fn imp_p1_intra(app: &mut AppWorld) {
    let csv = concat!(
        "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
        "Jones,Sam,3215550101,10 Main St,Cocoa,FL,32922,,Ford,1965,Mustang,X\r\n",
        "Jones,Sam,3215550202,10 Main St,Cocoa,FL,32922,,Chevy,1969,Camaro,X\r\n",
    );
    app.imp_session = Some(CsvImportSession::new(
        parse_vehicles_csv(csv).unwrap(),
        vec![],
    ));
}
