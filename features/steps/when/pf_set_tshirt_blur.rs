use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer sets t-shirt size {idx:i32} to \"{value}\" and blurs")]
fn pf_set_tshirt_blur(app: &AppWorld, idx: i32, value: String) {
    let window = app.window();
    window.invoke_person_tshirt_edited(idx, value.into());
    window.invoke_person_tshirt_blur(idx);
}
