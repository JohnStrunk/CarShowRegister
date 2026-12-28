use rstest_bdd_macros::when;
use slint::Model;

use crate::steps::app_world::AppWorld;

#[when("the organizer removes all items in the person dialog")]
fn pf_remove_items(app: &mut AppWorld) {
    let window = app.window();
    while window.get_person_vehicles().row_count() > 0 {
        window.invoke_person_remove_vehicle(0);
    }
    while window.get_person_booths().row_count() > 0 {
        window.invoke_person_remove_booth(0);
    }
    for size_idx in 0..6 {
        window.invoke_person_tshirt_edited(size_idx, "0".into());
    }
}
