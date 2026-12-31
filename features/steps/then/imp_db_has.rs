use std::path::Path;

use car_show_register::registration::list_people;
use car_show_register::storage::ShowDatabase;
use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the active database shall contain the imported registrations")]
fn imp_db_has(app: &AppWorld) {
    let path = app
        .controller()
        .active_database_path()
        .expect("active db path");
    let db = ShowDatabase::open_existing(Path::new(&path)).expect("open db");
    let regs = list_people(&db).expect("list people");
    let _ = db.close();
    assert_eq!(regs.len(), 1);
    assert_eq!(regs[0].person.first_name, "Grace");
    assert_eq!(regs[0].person.last_name, "Taylor");
    assert_eq!(regs[0].person.state, "FL");
    assert_eq!(regs[0].vehicles.len(), 2);
}
