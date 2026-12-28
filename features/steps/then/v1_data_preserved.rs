use rstest_bdd_macros::then;
use rusqlite::Connection;

use car_show_register::registration::{get_show_config, list_people};

use crate::steps::app_world::AppWorld;

#[then("the upgraded database shall preserve existing settings, people, and items")]
fn v1_data_preserved(app: &mut AppWorld) {
    let db = app
        .open_result
        .as_ref()
        .and_then(|res| res.as_ref().ok())
        .expect("upgraded db must be open");

    let cfg = get_show_config(db).expect("read upgraded show config");
    assert_eq!(cfg.info.show_name, None);
    assert_eq!(cfg.info.start_date, None);
    assert_eq!(cfg.info.end_date, None);
    assert_eq!(cfg.prices.member_vehicle_fee_cents, 1500);
    assert_eq!(cfg.prices.non_member_vehicle_fee_cents, 2500);
    assert_eq!(cfg.prices.booth_space_fee_cents, 5000);

    let people = list_people(db).expect("list upgraded people");
    assert_eq!(people.len(), 1);
    let reg = &people[0];
    assert_eq!(reg.person.first_name, "Ada");
    assert_eq!(reg.person.phone.as_deref(), Some("5125550101"));
    assert_eq!(reg.person.email.as_deref(), Some("ada@example.com"));
    assert_eq!(reg.vehicles.len(), 1);
    assert_eq!(reg.vehicles[0].car_number, 4);
    assert_eq!(reg.vendor_booths.len(), 1);
    assert_eq!(reg.tshirt_orders.len(), 1);

    let conn = Connection::open(db.path()).expect("open reader for trigger check");
    let trigger_count: i64 = conn
        .query_row(
            "SELECT count(*) FROM sqlite_master
             WHERE type = 'trigger' AND name = 'show_settings_next_car_number_non_decreasing';",
            [],
            |row| row.get(0),
        )
        .expect("check non-decreasing trigger");
    assert_eq!(trigger_count, 1);
}
