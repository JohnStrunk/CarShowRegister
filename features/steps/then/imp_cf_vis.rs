use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

#[then("the import conflict modal shall be visible")]
fn imp_cf_vis(app: &AppWorld) {
    assert!(
        app.window().get_import_conflict_visible(),
        "expected import conflict modal to be visible"
    );
}
