use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the filter dropdown shall be hidden")]
fn flt_dd_hidden(app: &AppWorld) {
    assert!(
        !app.window().get_filter_popup_visible(),
        "expected filter dropdown to be hidden"
    );
}
