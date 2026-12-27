use car_show_register::storage::{SQLITE_HEADER, ShowDatabase};
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;
use tempfile::TempDir;

use crate::steps::app_world::AppWorld;

#[when("show-storage opens random non-SQLite file payloads")]
fn storage_opens_random(app: &mut AppWorld) {
    let dir = TempDir::new().expect("failed to create temp directory");
    let mut runner = TestRunner::new(Config::with_cases(32));
    let mut failures = Vec::new();
    let strategy = prop::collection::vec(any::<u8>(), 0..512)
        .prop_filter("exclude valid SQLite headers", |bytes| {
            !bytes.starts_with(SQLITE_HEADER)
        });
    let result = runner.run(&strategy, |payload| {
        let path = dir.path().join("fuzz-invalid.sqlite");
        std::fs::write(&path, &payload).expect("failed to write payload fixture");
        let open_res = ShowDatabase::open_existing(&path);
        prop_assert!(
            matches!(
                open_res,
                Err(car_show_register::storage::StorageError::InvalidDatabase(_))
            ),
            "expected InvalidDatabase error for payload ({} bytes), got {:?}",
            payload.len(),
            open_res
        );
        let after = std::fs::read(&path).expect("failed to read file after failed open");
        prop_assert_eq!(after, payload, "failed open modified file bytes");
        Ok(())
    });
    if let Err(err) = result {
        failures.push(err.to_string());
    }
    app.prop_failures = failures;
}
