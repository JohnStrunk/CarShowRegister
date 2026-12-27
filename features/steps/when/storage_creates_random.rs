use std::cell::Cell;

use car_show_register::storage::{SQLITE_HEADER, ShowDatabase};
use proptest::test_runner::{Config, TestRunner};
use rstest_bdd_macros::when;
use tempfile::TempDir;

use crate::steps::app_world::AppWorld;

#[when("show-storage creates new databases for random filename stems")]
fn storage_creates_random(app: &mut AppWorld) {
    let dir = TempDir::new().expect("failed to create temp directory");
    let mut runner = TestRunner::new(Config::with_cases(24));
    let mut failures = Vec::new();
    let strategy = "[a-zA-Z0-9_-]{1,24}";
    let counter = Cell::new(0usize);
    let result = runner.run(&strategy, |stem| {
        let next = counter.get() + 1;
        counter.set(next);
        let path = dir.path().join(format!("{stem}_{next}"));
        let db = ShowDatabase::create_new(&path).map_err(|err| {
            proptest::test_runner::TestCaseError::fail(format!(
                "create_new failed for {}: {err}",
                path.display()
            ))
        })?;
        let created_path = db.path().to_path_buf();
        if created_path.extension().and_then(|e| e.to_str()) != Some("sqlite") {
            return Err(proptest::test_runner::TestCaseError::fail(format!(
                "expected .sqlite extension, got {}",
                created_path.display()
            )));
        }
        let bytes = std::fs::read(&created_path).expect("failed to read created database");
        if bytes.len() < SQLITE_HEADER.len() || &bytes[..16] != SQLITE_HEADER {
            return Err(proptest::test_runner::TestCaseError::fail(format!(
                "created file {} lacks valid SQLite 3 header",
                created_path.display()
            )));
        }
        Ok(())
    });
    if let Err(err) = result {
        failures.push(err.to_string());
    }
    app.prop_failures = failures;
}
