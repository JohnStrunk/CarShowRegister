use std::cell::Cell;

use proptest::prelude::*;
use proptest::test_runner::TestRunner;
use rstest_bdd_macros::when;
use rusqlite::Connection;

use car_show_register::storage::{CURRENT_SCHEMA_VERSION, ShowDatabase, StorageError};

use crate::steps::app_world::AppWorld;

#[when("show-storage opens random higher schema version databases")]
fn open_rand_higher(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir().to_path_buf();
    let mut runner = TestRunner::new(ProptestConfig::with_cases(24));
    let counter = Cell::new(0usize);
    let mut failures = Vec::new();

    let result = runner.run(&((CURRENT_SCHEMA_VERSION + 1)..=1_000_000i64), |ver| {
        let idx = counter.get() + 1;
        counter.set(idx);
        let db_path = dir.join(format!("higher-{idx}.sqlite"));
        {
            let conn = Connection::open(&db_path).expect("seed higher version db");
            conn.execute_batch(&format!(
                "PRAGMA journal_mode = DELETE; PRAGMA user_version = {ver};"
            ))
            .expect("set higher user_version");
        }
        let before = std::fs::read(&db_path).expect("read before");
        let open_res = ShowDatabase::open_existing(&db_path);
        let after = std::fs::read(&db_path).expect("read after");
        prop_assert!(
            matches!(
                open_res,
                Err(StorageError::UnsupportedSchemaVersion { found, supported })
                if found == ver && supported == CURRENT_SCHEMA_VERSION
            ),
            "expected UnsupportedSchemaVersion({ver}, {CURRENT_SCHEMA_VERSION})"
        );
        prop_assert_eq!(after, before, "file bytes must stay unchanged");
        Ok(())
    });

    if let Err(err) = result {
        failures.push(format!("{err:?}"));
    }
    app.check_count = counter.get();
    app.prop_failures = failures;
}
