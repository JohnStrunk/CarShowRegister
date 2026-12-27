use rstest_bdd_macros::then;
use rusqlite::Connection;

use crate::steps::app_world::AppWorld;

#[then("an independent SQLite connection shall observe the committed change immediately")]
fn reader_sees_change(app: &AppWorld) {
    let path = app
        .created_db_path
        .as_ref()
        .expect("created database path must be recorded");
    let reader = Connection::open(path).expect("failed to open independent reader connection");
    let version: i64 = reader
        .query_row("PRAGMA user_version;", [], |row| row.get(0))
        .expect("failed to read user_version from independent reader");
    assert_eq!(
        version, 42,
        "expected immediate persisted user_version 42, got {version}"
    );
}
