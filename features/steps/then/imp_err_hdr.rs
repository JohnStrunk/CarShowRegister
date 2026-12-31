use car_show_register::csv_import::CsvImportError;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the CSV import error shall describe the header failure")]
fn imp_err_hdr(app: &AppWorld) {
    let err = app.imp_error.as_ref().expect("expected header error");
    assert!(matches!(err, CsvImportError::Header(_)));
    let msg = err.to_string();
    assert!(msg.contains("missing required column"), "{msg}");
    assert!(msg.contains("duplicate required column"), "{msg}");
}
