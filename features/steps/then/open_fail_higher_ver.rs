use rstest_bdd_macros::then;

use car_show_register::storage::{CURRENT_SCHEMA_VERSION, StorageError};

use crate::steps::app_world::AppWorld;

#[then("opening shall fail with an unsupported schema version error")]
fn open_fail_higher_ver(app: &mut AppWorld) {
    let result = app.open_result.as_ref().expect("open_result must be set");
    assert!(
        matches!(
            result,
            Err(StorageError::UnsupportedSchemaVersion { found, supported })
            if *found > CURRENT_SCHEMA_VERSION && *supported == CURRENT_SCHEMA_VERSION
        ),
        "expected UnsupportedSchemaVersion error"
    );
}
