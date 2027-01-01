use car_show_register::csv_import::CsvImportError;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the CSV import error shall list every invalid row number")]
fn imp_err_rows(app: &AppWorld) {
    let err = app.imp_error.as_ref().expect("expected invalid rows error");
    match err {
        CsvImportError::InvalidRows(list) => {
            assert_eq!(list.len(), 2);
            let msg = err.to_string();
            assert!(msg.contains("Row 2"), "{msg}");
            assert!(msg.contains("Row 4"), "{msg}");
        }
        other => panic!("expected InvalidRows, got {other:?}"),
    }
}
