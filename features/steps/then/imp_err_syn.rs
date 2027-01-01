use car_show_register::csv_import::CsvImportError;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the CSV import error shall describe the syntax failure")]
fn imp_err_syn(app: &AppWorld) {
    let err = app.imp_error.as_ref().expect("expected syntax error");
    assert!(matches!(err, CsvImportError::Syntax(_)));
    let msg = err.to_string();
    assert!(msg.contains("unterminated quoted field"), "{msg}");
}
