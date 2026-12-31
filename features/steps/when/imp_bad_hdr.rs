use car_show_register::csv_import::parse_vehicles_csv;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("vehicle CSV import parses a CSV with missing and duplicate headers")]
fn imp_bad_hdr(app: &mut AppWorld) {
    let csv = "Last Name,Last Name,First Name\r\nAdams,Adams,Alice\r\n";
    app.imp_error = parse_vehicles_csv(csv).err();
}
