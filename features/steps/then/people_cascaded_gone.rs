use rstest_bdd_macros::then;
use rusqlite::Connection;

use car_show_register::registration::list_people;

use crate::steps::app_world::AppWorld;

#[then("both people and all cascaded items shall be removed")]
fn people_cascaded_gone(app: &mut AppWorld) {
    let db = app.active_db.as_ref().expect("active_db must be open");
    assert!(list_people(db).expect("list_people").is_empty());

    let conn = Connection::open(db.path()).expect("open db to verify cascade");
    for table in ["people", "vehicles", "vendor_booths", "tshirt_orders"] {
        let count: i64 = conn
            .query_row(&format!("SELECT count(*) FROM {table};"), [], |row| {
                row.get(0)
            })
            .expect("count rows");
        assert_eq!(count, 0, "table {table} must be empty after cascade");
    }
}
