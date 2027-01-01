use car_show_register::csv_import::parse_vehicles_csv;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("vehicle CSV import parses a CSV with multiple invalid rows")]
fn imp_bad_rows(app: &mut AppWorld) {
    let csv = concat!(
        "Last Name,First Name,Phone Number,Address,City,State,Zip Code,Email,Make,Year,Model,Member\r\n",
        "Adams,Alice,,1 Main St,Cocoa,FL,32922,,Ford,999,Mustang,maybe\r\n",
        "Baker,Bob,3215550100,2 Oak Ave,Cocoa,FL,32922,,Chevy,1969,Camaro,X\r\n",
        ",Cara,123, ,Cocoa,FL,32922,,Ford,abcd,Model A,\r\n",
    );
    app.imp_error = parse_vehicles_csv(csv).err();
}
