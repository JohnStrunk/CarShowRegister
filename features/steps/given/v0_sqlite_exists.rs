use rstest_bdd_macros::given;
use rusqlite::Connection;

use crate::steps::app_world::AppWorld;

#[given("an uninitialized version 0 SQLite show database exists")]
fn v0_sqlite_exists(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("v0-show.sqlite");
    {
        let conn = Connection::open(&db_path).expect("failed to create v0 sqlite file");
        conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 0;")
            .expect("failed to seed v0 user_version");
    }
    app.existing_file = Some(db_path);
}
