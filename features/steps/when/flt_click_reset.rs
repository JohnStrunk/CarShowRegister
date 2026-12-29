use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer clicks the filter dropdown Reset button")]
fn flt_click_reset(app: &mut AppWorld) {
    app.window().invoke_filter_reset_clicked();
}
