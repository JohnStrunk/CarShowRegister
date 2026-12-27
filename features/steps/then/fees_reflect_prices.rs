use rstest_bdd_macros::then;

use car_show_register::registration::get_person;

use crate::steps::app_world::AppWorld;

#[then("the person's fees due shall reflect the updated unit prices")]
fn fees_reflect_prices(app: &mut AppWorld) {
    let db = app.active_db.as_ref().expect("active_db must be open");
    let pid = app.active_person_id.expect("active_person_id must be set");
    let reg = get_person(db, pid).expect("get_person");
    assert_eq!(reg.fees_due_cents, 2500 + 5000 + 2000);
}
