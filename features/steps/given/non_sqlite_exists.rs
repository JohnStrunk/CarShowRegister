use rstest_bdd_macros::given;

use crate::steps::app_world::AppWorld;

#[given("a non-SQLite file exists")]
fn non_sqlite_exists(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let path = dir.join("not-a-database.sqlite");
    let content = b"this is definitely not a sqlite database file\n".to_vec();
    std::fs::write(&path, &content).expect("failed to write non-SQLite fixture");
    app.existing_file = Some(path);
    app.existing_bytes = Some(content);
}
