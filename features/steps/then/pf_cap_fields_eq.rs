use rstest_bdd_macros::then;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[then("all capitalized person, vehicle, and booth fields shall match expected casing")]
fn pf_cap_fields_eq(app: &AppWorld) {
    let window = app.window();
    assert_eq!(window.get_person_first_name().as_str(), "Mary Jane");
    assert_eq!(window.get_person_last_name().as_str(), "Van Der Berg");
    assert_eq!(window.get_person_street_address().as_str(), "123 Oak St");
    assert_eq!(window.get_person_city().as_str(), "Palm Springs");

    let veh = window
        .get_person_vehicles()
        .row_data(0)
        .expect("vehicle row 0");
    assert_eq!(veh.make.as_str(), "Ford");
    assert_eq!(veh.model.as_str(), "GT40 Coupe");

    let booth = window.get_person_booths().row_data(0).expect("booth row 0");
    assert_eq!(booth.company_name.as_str(), "Acme Auto Parts");
}
