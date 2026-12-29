use std::path::Path;

use rstest_bdd_macros::then;

use car_show_register::registration::list_people;
use car_show_register::storage::ShowDatabase;

use crate::steps::app_world::AppWorld;

#[then("the saved database record shall contain capitalized person, vehicle, and booth fields")]
fn pf_db_cap_saved(app: &AppWorld) {
    let path = app
        .controller()
        .active_database_path()
        .expect("active database path");
    let db = ShowDatabase::open_existing(Path::new(&path)).expect("reopen db");
    let people = list_people(&db).expect("list people");
    let found = people
        .into_iter()
        .find(|reg| reg.person.phone.as_deref() == Some("3055550199"))
        .expect("saved person not found in db");
    assert_eq!(found.person.first_name, "Jean-Luc");
    assert_eq!(found.person.last_name, "De La Cruz");
    assert_eq!(found.person.street_address, "123 Oak-Ridge Rd");
    assert_eq!(found.person.city, "Bel-Air");
    assert_eq!(found.vehicles[0].make, "Ford");
    assert_eq!(found.vehicles[0].model, "F-150 Lightning");
    assert_eq!(
        found.vendor_booths[0].company_name.as_deref(),
        Some("Acme Auto-Parts")
    );
}
