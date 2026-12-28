use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the person dialog state index shall be {expected:i32}")]
fn pf_state_idx_eq(app: &AppWorld, expected: i32) {
    assert_eq!(app.window().get_person_state_index(), expected);
}
