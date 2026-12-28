use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the person dialog paid shall be \"{expected}\"")]
fn pf_paid_eq(app: &AppWorld, expected: String) {
    assert_eq!(app.window().get_person_paid().as_str(), expected);
}
