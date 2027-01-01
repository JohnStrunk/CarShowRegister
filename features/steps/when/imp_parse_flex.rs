use car_show_register::csv_import::parse_vehicles_csv;
use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;
use crate::steps::csv_import_helper::flexible_headers_csv;

#[when("vehicle CSV import parses a flexible CSV with reordered headers and Member variants")]
fn imp_parse_flex(app: &mut AppWorld) {
    app.imp_parsed_rows = parse_vehicles_csv(flexible_headers_csv()).expect("parse flexible csv");
}
