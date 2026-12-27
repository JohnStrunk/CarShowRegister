use car_show_register::storage::StorageError;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("creating the database shall fail with an already-exists error")]
fn create_already_exists(app: &AppWorld) {
    let result = app
        .create_result
        .as_ref()
        .expect("create_new must have been called");
    assert!(
        matches!(result, Err(StorageError::AlreadyExists(_))),
        "expected AlreadyExists error, got {result:?}"
    );
}
