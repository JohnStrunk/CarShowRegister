use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer enters \"{value}\" as filter minimum year")]
fn flt_set_min_yr(app: &mut AppWorld, value: String) {
    app.window().invoke_filter_year_min_edited(value.into());
}
