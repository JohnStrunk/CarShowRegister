use std::path::Path;

use rstest_bdd_macros::then;

use car_show_register::registration::list_people;
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[then(
    "the database shall contain \"{display_name}\" with state \"{state}\", phone \"{phone}\", paid {paid:i64}"
)]
fn pf_db_contains(app: &AppWorld, display_name: String, state: String, phone: String, paid: i64) {
    let path = app
        .controller()
        .active_database_path()
        .expect("active database path");
    let db = ShowDatabase::open_existing(Path::new(&path)).expect("reopen db");
    let people = list_people(&db).expect("list people");
    let found = people
        .into_iter()
        .find(|reg| format!("{}, {}", reg.person.last_name, reg.person.first_name) == display_name)
        .unwrap_or_else(|| panic!("person '{display_name}' not found in db"));
    assert_eq!(found.person.state, state);
    assert_eq!(found.person.phone.as_deref(), Some(phone.as_str()));
    assert_eq!(found.person.fees_paid_cents, paid);
}
