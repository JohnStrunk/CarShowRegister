use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the filter minimum year input shall be \"{expected}\"")]
fn flt_min_yr_eq(app: &AppWorld, expected: String) {
    assert_eq!(
        app.window().get_filter_year_min_text().as_str(),
        expected.as_str()
    );
}
