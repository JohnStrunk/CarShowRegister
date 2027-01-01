use std::path::Path;

use car_show_register::registration::list_people;
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the active database shall reflect the updated imported person")]
fn imp_db_upd(app: &AppWorld) {
    let path = app
        .controller()
        .active_database_path()
        .expect("active db path");
    let db = ShowDatabase::open_existing(Path::new(&path)).expect("open db");
    let regs = list_people(&db).expect("list people");
    let _ = db.close();
    let bob = regs
        .iter()
        .find(|r| r.person.first_name == "Bob" && r.person.last_name == "Smith")
        .expect("Bob Smith present");
    assert_eq!(bob.person.street_address, "999 New Address Ln");
    assert_eq!(bob.person.email.as_deref(), Some("bob.new@example.com"));
}
