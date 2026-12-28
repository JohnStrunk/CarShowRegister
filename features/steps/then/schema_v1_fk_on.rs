use rstest_bdd_macros::then;
use rusqlite::Connection;

use car_show_register::storage::CURRENT_SCHEMA_VERSION;

use crate::steps::app_world::AppWorld;

#[then("the database schema version shall be 2 with foreign keys enabled")]
fn schema_v1_fk_on(app: &mut AppWorld) {
    let path = if let Some(db) = app.active_db.as_ref() {
        assert_eq!(
            db.schema_version().expect("schema_version"),
            CURRENT_SCHEMA_VERSION
        );
        assert!(
            db.foreign_keys_enabled().expect("foreign_keys"),
            "foreign_keys must be enabled on active_db"
        );
        db.path().to_path_buf()
    } else if let Some(Ok(db)) = app.open_result.as_ref() {
        assert_eq!(
            db.schema_version().expect("schema_version"),
            CURRENT_SCHEMA_VERSION
        );
        assert!(
            db.foreign_keys_enabled().expect("foreign_keys"),
            "foreign_keys must be enabled on opened db"
        );
        db.path().to_path_buf()
    } else {
        panic!("expected an open database");
    };

    let conn = Connection::open(&path).expect("verify user_version on disk");
    let version: i64 = conn
        .query_row("PRAGMA user_version;", [], |row| row.get(0))
        .expect("read user_version");
    assert_eq!(version, 2);
}
