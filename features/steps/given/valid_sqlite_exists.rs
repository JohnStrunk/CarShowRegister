use rstest_bdd_macros::given;

use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[given("a valid existing SQLite show database file exists")]
fn valid_sqlite_exists(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("existing-show.sqlite");
    ShowDatabase::create_new(&db_path)
        .expect("failed to seed valid schema v1 SQLite database")
        .close()
        .expect("failed to close seeded SQLite database");
    let bytes = std::fs::read(&db_path).expect("failed to read seeded SQLite database");
    app.existing_file = Some(db_path);
    app.existing_bytes = Some(bytes);
}
