use rstest_bdd_macros::when;

use crate::steps::app_world::AppWorld;

#[when("the organizer enters \"{value}\" as filter maximum year")]
fn flt_set_max_yr(app: &mut AppWorld, value: String) {
    app.window().invoke_filter_year_max_edited(value.into());
}
