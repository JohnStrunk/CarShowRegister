use rstest_bdd_macros::then;
use rusqlite::Connection;

use crate::steps::app_world::AppWorld;

#[then("application exit shall complete without error")]
fn exit_ok_with_db(app: &AppWorld) {
    assert!(
        app.exit_completed,
        "expected OS window-close exit to complete while database was open"
    );
    let path = app
        .created_db_path
        .as_ref()
        .expect("active database path must be recorded");
    let reader = Connection::open(path).expect("failed to reopen database after exit");
    let version: i64 = reader
        .query_row("PRAGMA user_version;", [], |row| row.get(0))
        .expect("failed to query user_version after exit");
    assert_eq!(
        version, 99,
        "expected immediate update (user_version 99) to survive exit, got {version}"
    );
}
