use rstest_bdd_macros::given;
use rusqlite::Connection;

use crate::steps::app_world::AppWorld;

#[given("a SQLite show database with an unsupported higher schema version exists")]
fn higher_ver_exists(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("future-show.sqlite");
    {
        let conn = Connection::open(&db_path).expect("failed to create future sqlite file");
        conn.execute_batch("PRAGMA journal_mode = DELETE; PRAGMA user_version = 99;")
            .expect("failed to seed future user_version");
    }
    let bytes = std::fs::read(&db_path).expect("failed to read future sqlite file");
    app.existing_file = Some(db_path);
    app.existing_bytes = Some(bytes);
}
