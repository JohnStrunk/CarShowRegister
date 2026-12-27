use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("opening the database shall succeed")]
fn open_db_succeeded(app: &AppWorld) {
    let result = app
        .open_result
        .as_ref()
        .expect("open_existing must have been called");
    assert!(result.is_ok(), "expected open to succeed, got {result:?}");
}
