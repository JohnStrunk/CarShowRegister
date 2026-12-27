use rstest_bdd_macros::given;
use rusqlite::Connection;

use crate::steps::app_world::AppWorld;

#[given("a valid existing SQLite show database file exists")]
fn valid_sqlite_exists(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("existing-show.sqlite");
    {
        let conn = Connection::open(&db_path).expect("failed to seed SQLite database");
        conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 7;")
            .expect("failed to initialize seeded SQLite database");
    }
    let bytes = std::fs::read(&db_path).expect("failed to read seeded SQLite database");
    app.existing_file = Some(db_path);
    app.existing_bytes = Some(bytes);
}
