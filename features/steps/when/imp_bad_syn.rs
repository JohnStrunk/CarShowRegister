use car_show_register::csv_import::parse_vehicles_csv;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("vehicle CSV import parses a CSV with an unterminated quote")]
fn imp_bad_syn(app: &mut AppWorld) {
    let csv = concat!(
        "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
        "\"Unclosed,Alice,3215550100,1 Main St,Cocoa,FL,32922,,Ford,1965,Mustang,X\r\n",
    );
    app.imp_error = parse_vehicles_csv(csv).err();
}
