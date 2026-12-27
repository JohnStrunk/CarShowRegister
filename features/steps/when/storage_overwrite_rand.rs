use car_show_register::storage::{ShowDatabase, StorageError};
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;
use tempfile::TempDir;

use crate::steps::app_world::AppWorld;

#[when("show-storage attempts to create new databases over random existing files")]
fn storage_overwrite_rand(app: &mut AppWorld) {
    let dir = TempDir::new().expect("failed to create temp directory");
    let mut runner = TestRunner::new(Config::with_cases(24));
    let mut failures = Vec::new();
    let strategy = prop::collection::vec(any::<u8>(), 0..256);
    let result = runner.run(&strategy, |payload| {
        let path = dir.path().join("do-not-overwrite.sqlite");
        std::fs::write(&path, &payload).expect("failed to seed existing file");
        let res = ShowDatabase::create_new(&path);
        prop_assert!(
            matches!(res, Err(StorageError::AlreadyExists(_))),
            "expected AlreadyExists error, got {res:?}"
        );
        let after = std::fs::read(&path).expect("failed to read file after refused overwrite");
        prop_assert_eq!(after, payload, "refused overwrite modified existing file");
        Ok(())
    });
    if let Err(err) = result {
        failures.push(err.to_string());
    }
    app.prop_failures = failures;
}
