use car_show_register::registration::{get_next_car_number, list_people};
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the committed database shall preserve existing fields and apply defaults to new records")]
fn imp_db_pres(app: &AppWorld) {
    let db_path = app.imp_db_path.as_ref().expect("db path");
    let db = ShowDatabase::open_existing(db_path).expect("open db");
    let regs = list_people(&db).expect("list");
    let next_car = get_next_car_number(&db).expect("next car");
    let _ = db.close();

    let bob = regs
        .iter()
        .find(|r| r.person.last_name == "Smith")
        .expect("Bob Smith");
    assert_eq!(bob.person.fees_paid_cents, 4500);
    assert_eq!(bob.person.email.as_deref(), Some("bob@example.com"));
    assert_eq!(bob.vendor_booths.len(), 1);
    assert_eq!(bob.tshirt_orders.len(), 1);
    assert_eq!(bob.vehicles[0].model, "Special");
    assert_eq!(bob.vehicles[0].car_number, 1);
    assert!(bob.vehicles[0].is_featured);

    let ada = regs
        .iter()
        .find(|r| r.person.last_name == "Grace")
        .expect("Ada Grace");
    assert_eq!(ada.person.fees_paid_cents, 0);
    assert_eq!(ada.vehicles[0].car_number, 2);
    assert!(!ada.vehicles[0].is_featured);
    assert_eq!(next_car, 3);
}
