use rstest_bdd_macros::then;

use crate::steps::app_world::AppWorld;

const FULL_LICENSE: &str = include_str!("../../../LICENSE");

#[then("the license modal shall be visible with the full AGPL-3.0 license text")]
fn license_modal_vis(app: &AppWorld) {
    let window = app.window();
    assert!(
        window.get_license_modal_visible(),
        "expected license modal to be visible"
    );
    assert_eq!(
        window.get_license_modal_text().as_str(),
        FULL_LICENSE,
        "expected license modal text to match LICENSE file"
    );
}
