use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer toggles person club member to {member}")]
fn pf_set_member(app: &mut AppWorld, member: String) {
    let flag: bool = member.parse().expect("valid bool for member");
    app.window().invoke_person_member_toggled(flag);
}
