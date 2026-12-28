use rstest_bdd_macros::given;
use rusqlite::Connection;

use car_show_register::registration::update_show_prices;
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;
use crate::steps::cfg_helper::seed_custom_prices;

#[given("a valid existing SQLite show database with custom configuration exists")]
fn custom_cfg_db(app: &mut AppWorld) {
    let dir = app.ensure_temp_dir();
    let db_path = dir.join("custom-config-show.sqlite");
    let mut db =
        ShowDatabase::create_new(&db_path).expect("failed to create custom config database");
    let prices = seed_custom_prices();
    update_show_prices(&mut db, &prices).expect("failed to seed custom show prices");
    db.close().expect("failed to close seeded database");

    let conn = Connection::open(&db_path).expect("failed to reopen seeded database");
    conn.execute(
        "UPDATE show_settings SET next_car_number = 7 WHERE id = 1;",
        [],
    )
    .expect("failed to seed next_car_number");
    drop(conn);

    app.expected_prices = Some(prices);
    app.expected_next_car_number = Some(7);
    app.existing_file = Some(db_path);
}
