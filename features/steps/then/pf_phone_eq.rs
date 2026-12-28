use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the person dialog phone shall be \"{expected}\"")]
fn pf_phone_eq(app: &AppWorld, expected: String) {
    assert_eq!(app.window().get_person_phone().as_str(), expected);
}
